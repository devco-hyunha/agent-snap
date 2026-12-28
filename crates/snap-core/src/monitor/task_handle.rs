//! 감시 태스크 전달 메시지(`MonitorFeed`)와 완료 대기 손(`MonitorTaskHandle`).

use crate::llm::ChunkDelta;

/// 감시로 넘기는 요청 하나. 스트림에서 새로 붙은 델타 사본만 담음.
pub struct MonitorFeed {
    /// 감시로 보낼 델타 사본.
    pub chunk: ChunkDelta,
}

/// 감시 태스크 완료 대기 손. 배선 송신자를 모두 닫은 뒤 `finish`로 처리를 마침.
pub struct MonitorTaskHandle {
    /// 띄워 둔 감시 태스크 핸들.
    handle: tokio::task::JoinHandle<()>,
}

impl MonitorTaskHandle {
    /// 태스크 핸들로 완료 대기 손을 만듦.
    pub(super) const fn new(handle: tokio::task::JoinHandle<()>) -> Self {
        Self { handle }
    }

    /// 남은 델타 사본을 모두 처리할 때까지 감시 태스크 종료를 기다림.
    pub async fn finish(self) {
        let _ = self.handle.await;
    }
}
