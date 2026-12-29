//! 세션 라우트 요청·응답 본문 파싱과 조립. 내부 자료와 HTTP 본문 사이의 모양만 바꿈.
//! 필드 이름이 그대로 JSON 키가 됨(serde rename 상수는 못 쓰므로 키=필드 이름으로 맞춤).

use crate::server::session::body_types::AddressResponseBody;
use crate::server::session::body_types::BodyError;
use crate::server::session::body_types::ContinueBody;
use crate::server::session::body_types::ContinueResponseBody;
use crate::server::session::body_types::CreateResponseBody;
use crate::server::session::body_types::RenameBody;
use crate::server::session::body_types::SettingsBody;
use crate::server::session::body_types::TurnResponseBody;
use crate::session::ResumeResult;
use crate::session::StoredTurn;

/// 텍스트를 이어 가기 본문으로 해석. 빈 프로젝트 경로는 거부.
pub fn parse_continue_body(text: &str) -> Result<ContinueBody, BodyError> {
    let body: ContinueBody = serde_json::from_str(text).map_err(|_| BodyError::Unparsable)?;
    if body.project.trim().is_empty() {
        return Err(BodyError::EmptyProject);
    }
    Ok(body)
}

/// 지목 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn address_body(session_id: &str) -> AddressResponseBody {
    AddressResponseBody {
        session_id: session_id.to_owned(),
    }
}

/// 이어 가기 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn continue_body(session_id: &str, result: &ResumeResult) -> ContinueResponseBody {
    let total_tokens: u64 = result
        .turns
        .iter()
        .map(|t| t.prompt_tokens.saturating_add(t.completion_tokens))
        .sum();
    ContinueResponseBody {
        session_id: session_id.to_owned(),
        turns: result.turns.clone(),
        skipped_reasons: result.skipped_reasons.clone(),
        prompt_tokens: Some(total_tokens),
        context_window: None,
    }
}

/// 텍스트를 이름 변경 본문으로 해석. 빈 이름은 거부.
pub fn parse_rename_body(text: &str) -> Result<RenameBody, BodyError> {
    let body: RenameBody = serde_json::from_str(text).map_err(|_| BodyError::Unparsable)?;
    if body.name.trim().is_empty() {
        return Err(BodyError::EmptyName);
    }
    Ok(body)
}

/// 텍스트를 설정 쓰기 본문으로 해석.
pub fn parse_settings_body(text: &str) -> Result<SettingsBody, BodyError> {
    serde_json::from_str(text).map_err(|_| BodyError::Unparsable)
}

/// 생성 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn create_body(session_id: &str) -> CreateResponseBody {
    CreateResponseBody {
        session_id: session_id.to_owned(),
    }
}

/// 턴 실행 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn turn_body(session_id: &str, turn: &StoredTurn) -> TurnResponseBody {
    TurnResponseBody {
        session_id: session_id.to_owned(),
        turn: turn.clone(),
    }
}
