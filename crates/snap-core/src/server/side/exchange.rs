//! 사이드 채팅 메시지 교환. 사용자 메시지 저장 → 모델 단발 호출 → 응답 메시지 저장 순서로 진행.

use std::time::SystemTime;

use crate::server::side::run::SideRunMaterials;
use crate::server::side::run::ask_side;
use crate::server::side::store::append_side_message;
use crate::server::side::store::read_side_messages;
use crate::server::side::types::SideMessage;
use crate::session::redact_text;

/// 교환 실패 이유. 값 대신 이유만 밝힘.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeError {
    /// 사이드 파일을 읽거나 쓰지 못함.
    StoreFailed,

    /// 모델을 준비하거나 호출하지 못함.
    ModelFailed,
}

/// 사용자 메시지를 저장하고 모델을 한 번 돌려 어시스턴트 응답까지 저장함.
/// 새로 저장된 두 메시지를 순서대로 돌려줌.
pub async fn exchange(
    materials: &SideRunMaterials<'_>,
    session_id: &str,
    text: &str,
    model: Option<&str>,
) -> Result<Vec<SideMessage>, ExchangeError> {
    let user = SideMessage {
        role: "user".to_owned(),
        content: redact_text(text),
        at: now_seconds(),
    };
    append_side_message(materials.project_dir, session_id, &user)
        .map_err(|_| ExchangeError::StoreFailed)?;
    let history = read_side_messages(materials.project_dir, session_id);
    let answer = ask_side(materials, &history, model)
        .await
        .map_err(|_| ExchangeError::ModelFailed)?;
    let assistant = SideMessage {
        role: "assistant".to_owned(),
        content: redact_text(&answer),
        at: now_seconds(),
    };
    append_side_message(materials.project_dir, session_id, &assistant)
        .map_err(|_| ExchangeError::StoreFailed)?;
    Ok(vec![user, assistant])
}

/// 유닉 초 현재 시각.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
