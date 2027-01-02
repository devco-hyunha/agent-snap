//! 사이드 채팅 라우트. 토큰·접근 범위 확인 뒤 같은 세션의 별도 스레드로 메시지를 오가게 함.

use crate::consts::server::SESSION_BODY_FAILED_STATUS;
use crate::consts::server::SESSION_READ_FAILED_STATUS;
use crate::consts::server::SIDE_MODEL_FAILED_STATUS;
use crate::server::session::guard::check_scope;
use crate::server::session::guard::check_token;
use crate::server::session::rejection::Rejection;
use crate::server::session::rejection::status_of;
use crate::server::session::types::RouterContext;
use crate::server::side::exchange::ExchangeError;
use crate::server::side::exchange::exchange;
use crate::server::side::run::SideRunMaterials;
use crate::server::side::store::read_side_messages;
use crate::server::side::types::SideListResponseBody;
use crate::server::side::types::SidePostBody;
use crate::server::side::types::SidePostResponseBody;
use crate::server::side::types::SideRouteBody;
use crate::server::side::types::SideRouteOutcome;

/// 사이드 채팅 조회 라우트. 토큰·접근 범위 확인 뒤 별도 스레드의 메시지 목록을 돌려줌.
pub fn side_get_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &std::path::Path,
) -> SideRouteOutcome {
    if let Err(rejection) = guard(context, header_value, session_id, project_dir) {
        return rejected(rejection);
    }
    let messages = read_side_messages(project_dir, session_id);
    SideRouteOutcome {
        status: 200,
        body: Some(SideRouteBody::List(SideListResponseBody { messages })),
    }
}

/// 사이드 채팅 전송 라우트. 본문을 검사한 뒤 교환 정본에 저장과 모델 호출을 맡김.
pub async fn side_post_route(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    materials: &SideRunMaterials<'_>,
    body_text: &str,
) -> SideRouteOutcome {
    if let Err(rejection) = guard(context, header_value, session_id, materials.project_dir) {
        return rejected(rejection);
    }
    let Ok(parsed) = serde_json::from_str::<SidePostBody>(body_text) else {
        return SideRouteOutcome {
            status: SESSION_BODY_FAILED_STATUS,
            body: None,
        };
    };
    let text = parsed.text.trim();
    if text.is_empty() {
        return SideRouteOutcome {
            status: SESSION_BODY_FAILED_STATUS,
            body: None,
        };
    }
    match exchange(materials, session_id, text, parsed.model.as_deref()).await {
        Ok(messages) => SideRouteOutcome {
            status: 200,
            body: Some(SideRouteBody::Posted(SidePostResponseBody { messages })),
        },
        Err(ExchangeError::StoreFailed) => SideRouteOutcome {
            status: SESSION_READ_FAILED_STATUS,
            body: None,
        },
        Err(ExchangeError::ModelFailed) => SideRouteOutcome {
            status: SIDE_MODEL_FAILED_STATUS,
            body: None,
        },
    }
}

/// 토큰 인증과 접근 범위를 한 번에 확인함.
fn guard(
    context: &RouterContext,
    header_value: Option<&str>,
    session_id: &str,
    project_dir: &std::path::Path,
) -> Result<(), Rejection> {
    check_token(header_value, &context.token).and_then(|()| check_scope(project_dir, session_id))
}

/// 거부 결과. 거부 구분별 상태 코드를 붙임.
fn rejected(rejection: Rejection) -> SideRouteOutcome {
    SideRouteOutcome {
        status: status_of(rejection),
        body: None,
    }
}
