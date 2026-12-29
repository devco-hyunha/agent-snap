//! 턴 실행 중 interrupt 감시 태스크 및 드롭 가드.

use std::sync::Arc;
use std::time::Duration;

use crate::server::session::InterruptBoard;

/// interrupt 표시 확인 주기. 표시가 서면 취소 토큰을 발동함.
const INTERRUPT_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// 스코프 종료·Future 드롭·패닉 시 백그라운드 감시 태스크를 반드시 중단하는 가드.
pub(super) struct AbortOnDrop(pub(super) tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// interrupt 표시가 서면 취소 토큰을 발동하는 감시 창구.
pub(super) async fn watch_interrupt(
    interrupts: Arc<InterruptBoard>,
    session_id: String,
    cancel: tokio_util::sync::CancellationToken,
) {
    loop {
        if interrupts.halted_of(&session_id) {
            cancel.cancel();
            return;
        }
        tokio::time::sleep(INTERRUPT_POLL_INTERVAL).await;
    }
}
