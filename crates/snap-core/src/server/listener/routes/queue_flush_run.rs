//! 큐 즉시 전달 백그라운드 실행기. 활성 턴 종료 대기 후 새 턴을 실행.

use std::sync::Arc;
use std::time::Duration;

use crate::consts::server::QUEUE_FLUSH_WAIT_MAX_ATTEMPTS;
use crate::consts::server::QUEUE_FLUSH_WAIT_POLL_MS;
use crate::server::listener::routes::state::AppState;
use crate::server::listener::routes::turn_guard::ActiveTurnGuard;
use crate::server::session::turn_body_types::TurnRequestBody;
use crate::server::session::turn_run::TurnRunMaterials;
use crate::server::session::turn_run::run_and_store_turn;
use crate::server::stream::live_contract::LiveEvent;

/// 실행 중 턴이 있으면 중단 신호를 세우고 종료 뒤 큐 턴을 비동기 실행.
pub(super) fn spawn_flushed_turn(state: AppState, sid: String, parsed: TurnRequestBody) {
    let immediate = ActiveTurnGuard::try_acquire(&sid);
    if immediate.is_none() {
        state.interrupts.hold(&sid);
    }
    tokio::spawn(async move {
        let Some(_guard) = wait_guard(immediate, &sid).await else {
            state.live.push(&sid, LiveEvent::SessionEnd);
            return;
        };
        state.interrupts.release(&sid);
        let materials = TurnRunMaterials {
            config: &state.config,
            config_dir: &state.config_dir,
            working_dir: &state.project,
            board: Arc::clone(&state.live),
            approval: Arc::clone(&state.board),
            interrupts: Arc::clone(&state.interrupts),
            queues: Arc::clone(&state.queues),
        };
        if run_and_store_turn(&materials, &sid, &parsed).await.is_err() {
            state.live.push(&sid, LiveEvent::SessionEnd);
        }
    });
}

async fn wait_guard(initial: Option<ActiveTurnGuard>, sid: &str) -> Option<ActiveTurnGuard> {
    if initial.is_some() {
        return initial;
    }
    for _ in 0..QUEUE_FLUSH_WAIT_MAX_ATTEMPTS {
        tokio::time::sleep(Duration::from_millis(QUEUE_FLUSH_WAIT_POLL_MS)).await;
        if let Some(guard) = ActiveTurnGuard::try_acquire(sid) {
            return Some(guard);
        }
    }
    None
}
