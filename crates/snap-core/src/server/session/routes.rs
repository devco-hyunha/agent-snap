//! 세션 라우트 진입. 지목·이어 가기·생성·턴 실행 요청을 가드 뒤 코어 세션 함수로 이어 준다.
//! 확인 순서: 토큰 인증 → 본문 해석 → 접근 범위 → 코어 호출. HTTP 배선·리스너는 신호 변환만 맡음.

use std::path::Path;

use crate::jsonc::CstInputValue;
use crate::jsonc::edit_jsonc;
use crate::jsonc::parse_jsonc;
use crate::jsonc::write_text_atomic;
use crate::server::session::body::address_body;
use crate::server::session::body::continue_body;
use crate::server::session::body::create_body;
use crate::server::session::body::parse_continue_body;
use crate::server::session::body::parse_rename_body;
use crate::server::session::body::parse_settings_body;
use crate::server::session::body::turn_body;
use crate::server::session::body_types::ListResponseBody;
use crate::server::session::body_types::RenameResponseBody;
use crate::server::session::body_types::SessionSummary;
use crate::server::session::body_types::SettingsResponseBody;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::session::turn_body::parse_turn_body;
use crate::server::session::turn_run::TurnRunError;
use crate::server::session::turn_run::TurnRunMaterials;
use crate::server::session::turn_run::run_and_store_turn;
use crate::server::session::types::RouteBody;
use crate::server::session::types::RouteOutcome;
use crate::server::session::types::RouterContext;
use crate::server::session::types::TurnRouteMaterials;
use crate::session::archive_session;
use crate::session::create_session_file;
use crate::session::list_sessions;
use crate::session::new_session_id;
use crate::session::read_session_name;
use crate::session::resume_session;
use crate::session::write_session_name;

/// 지목 라우트. 토큰 인증 뒤 세션 ID 존재 확인까지만 함.
#[must_use]
pub fn session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> RouteOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    match guarded {
        Ok(()) => allowed(RouteBody::Addressed(address_body(session_id))),
        Err(rejection) => rejected(rejection),
    }
}

/// 이어 가기 라우트. 토큰 인증 뒤 본문을 해석하고 서버 기준 프로젝트 경로로 코어 이어 가기를 부름.
#[must_use]
pub fn continue_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
    body_text: &str,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    if parse_continue_body(body_text).is_err() {
        return rejected(Rejection::BodyRejected);
    }
    if let Err(rejection) = check_scope(project_dir, session_id) {
        return rejected(rejection);
    }
    match resume_session(project_dir, session_id) {
        Ok(resumed) => allowed(RouteBody::Continued(continue_body(session_id, &resumed))),
        Err(_) => rejected(Rejection::ReadFailed),
    }
}

/// 세션 목록 조회 라우트. 토큰 인증 뒤 프로젝트 폴더의 세션 ID 목록을 돌려줌.
#[must_use]
pub fn list_sessions_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let ids = list_sessions(project_dir);
    let sessions = ids
        .iter()
        .map(|id| SessionSummary {
            id: id.clone(),
            name: read_session_name(project_dir, id),
        })
        .collect();
    allowed(RouteBody::Listed(ListResponseBody {
        session_ids: ids,
        sessions,
    }))
}

/// 새 세션 생성 라우트. 토큰 인증 뒤 세션 파일을 만들고 새 세션 ID를 돌려줌.
#[must_use]
pub fn create_session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let session_id = new_session_id();
    match create_session_file(project_dir, &session_id) {
        Ok(()) => allowed(RouteBody::Created(create_body(&session_id))),
        Err(_) => rejected(Rejection::TurnStoreFailed),
    }
}

/// 세션 이름 변경 라우트. 토큰 인증·접근 범위 뒤 메타데이터 파일에 이름을 씀.
#[must_use]
pub fn rename_session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
    body_text: &str,
) -> RouteOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(rejection);
    }
    let body = match parse_rename_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(Rejection::BodyRejected),
    };
    if write_session_name(project_dir, session_id, &body.name).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Renamed(RenameResponseBody { name: body.name }))
}

/// 세션 아카이브 라우트. 토큰 인증·접근 범위 뒤 세션 파일을 아카이브 폴더로 옮김.
/// 영구 삭제가 아니라 기록을 남기고 목록에서 빼는 동작.
#[must_use]
pub fn archive_session_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &Path,
) -> RouteOutcome {
    let guarded = check_token(header_value, &context.token)
        .and_then(|()| check_scope(project_dir, session_id));
    if let Err(rejection) = guarded {
        return rejected(rejection);
    }
    let name = read_session_name(project_dir, session_id).unwrap_or_else(|| session_id.to_owned());
    if archive_session(project_dir, session_id).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Archived(RenameResponseBody { name }))
}

/// 턴 실행 라우트. 토큰 인증 뒤 본문을 해석하고 지목을 거친 뒤 `AgentLoop`를 실제로 돌림.
/// 실행 재료(설정·설정 폴더)는 호출부가 문맥에 담아 넘김.
pub async fn turn_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    body_text: &str,
    materials: &TurnRouteMaterials<'_>,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let body = match parse_turn_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(Rejection::BodyRejected),
    };
    if let Err(rejection) = check_scope(materials.project_dir, session_id) {
        return rejected(rejection);
    }
    let run_materials = TurnRunMaterials::from_route(materials);
    match run_and_store_turn(&run_materials, session_id, &body).await {
        Ok(turn) => allowed(RouteBody::Turned(turn_body(session_id, &turn))),
        Err(TurnRunError::PrepareFailed) => rejected(Rejection::TurnPrepareFailed),
        Err(TurnRunError::StoreFailed) => rejected(Rejection::TurnStoreFailed),
    }
}

/// 설정 조회 라우트. 토큰 인증 뒤 설정 파일에서 큐 깊이를 다시 읽어 싣음.
/// 파일이 없거나 해석되지 않으면 시작 시 로드한 메모리 값을 대신 싣음.
#[must_use]
pub fn read_settings_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
    fallback_depth: usize,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let config_path = project_dir.join("snap.jsonc");
    let queue_depth = read_queue_depth_file(&config_path).unwrap_or(fallback_depth);
    let language = read_language_file(&config_path);
    allowed(RouteBody::Settings(SettingsResponseBody {
        queue_depth,
        language,
    }))
}

/// 설정 파일에서 큐 깊이만 꺼냄. 파일이 없거나 해석되지 않으면 없음.
fn read_queue_depth_file(config_path: &Path) -> Option<usize> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let value = parse_jsonc(&text).ok()?;
    value
        .get("agent")?
        .get("queue_depth")?
        .as_u64()
        .map(|v| v as usize)
}

/// 설정 파일에서 언어 코드(`ko`·`en`)만 꺼냄.
fn read_language_file(config_path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(config_path).ok()?;
    let value = parse_jsonc(&text).ok()?;
    let lang = value.get("language")?.as_str()?;
    matches!(lang, "ko" | "en").then(|| lang.to_owned())
}

/// 설정 쓰기 라우트. 토큰 인증 뒤 큐 깊이를 주석·형식을 보존해 원자 저장함.
/// 기존 파일이 손상되어 해석 실패하면 덮어쓰지 않고 오류로 거부함.
#[must_use]
pub fn write_settings_route(
    context: &RouterContext,
    header_value: Option<&str>,
    body_text: &str,
    project_dir: &Path,
) -> RouteOutcome {
    if let Err(rejection) = check_token(header_value, &context.token) {
        return rejected(rejection);
    }
    let body = match parse_settings_body(body_text) {
        Ok(body) => body,
        Err(_) => return rejected(Rejection::BodyRejected),
    };
    if let Some(lang) = &body.language
        && !matches!(lang.as_str(), "ko" | "en")
    {
        return rejected(Rejection::BodyRejected);
    }
    let config_path = project_dir.join("snap.jsonc");
    if save_settings_jsonc(&config_path, body.queue_depth, body.language.as_deref()).is_err() {
        return rejected(Rejection::TurnStoreFailed);
    }
    allowed(RouteBody::Settings(SettingsResponseBody {
        queue_depth: body.queue_depth,
        language: body.language,
    }))
}

/// 기존 JSONC 주석·다른 필드를 유지한 채 `agent.queue_depth`와 선택 `language`만 원자 저장함.
fn save_settings_jsonc(
    config_path: &Path,
    queue_depth: usize,
    language: Option<&str>,
) -> Result<(), ()> {
    let text = match std::fs::read_to_string(config_path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "{}\n".to_owned(),
        Err(_) => return Err(()),
    };
    let mut non_object_agent = false;
    let edited = edit_jsonc(&text, |root| {
        if let Some(lang) = language {
            let lang_val = CstInputValue::String(lang.to_owned());
            if let Some(prop) = root.get("language") {
                prop.replace_with("language", lang_val);
            } else {
                root.append("language", lang_val);
            }
        }
        let Some(agent) = root.object_value_or_create("agent") else {
            non_object_agent = true;
            return;
        };
        let value = CstInputValue::Number(queue_depth.to_string());
        if let Some(prop) = agent.get("queue_depth") {
            prop.replace_with("queue_depth", value);
        } else {
            agent.append("queue_depth", value);
        }
    })
    .map_err(|_| ())?;
    if non_object_agent {
        return Err(());
    }
    write_text_atomic(config_path, &edited).map_err(|_| ())
}

/// 통과 결과.
fn allowed(body: RouteBody) -> RouteOutcome {
    RouteOutcome {
        status: 200,
        rejection: None,
        body: Some(body),
    }
}

/// 거부 결과. 거부 구분별 상태 코드를 붙임.
fn rejected(rejection: Rejection) -> RouteOutcome {
    RouteOutcome {
        status: status_of(rejection),
        rejection: Some(rejection),
        body: None,
    }
}
