//! 델타 관찰과 세션 종료 실시간 배선. 판정 로직을 복사하지 않고 정본 델타 관찰자만 부름.
//! 도구 왕복 배선은 `tool`, 확인 요청 배선은 `approval`이 맡음.

use std::sync::Arc;

use super::types::LiveTurnWiring;
use crate::server::stream::live_contract::LiveEvent;
use crate::server::stream::live_watcher::LiveWatcher;

/// 턴 실행용 델타 관찰자 하나를 만듦. 클라이언트 훅 배선은 호출부가 이 결과로 이음.
#[must_use]
pub fn delta_watcher(wiring: &LiveTurnWiring<'_>, session_id: &str) -> LiveWatcher {
    LiveWatcher::new(Arc::clone(wiring.board), session_id.to_owned())
}

/// 턴이 끝났음을 실시간 자리에 쌓음.
pub fn push_session_end(wiring: &LiveTurnWiring<'_>, session_id: &str) {
    wiring.board.push(session_id, LiveEvent::SessionEnd);
}
