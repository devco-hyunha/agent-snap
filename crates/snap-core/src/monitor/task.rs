//! 감시 태스크 배선. 스트림 델타를 채널로 넘겨 별도 태스크에서 감시하고, 표시 경로는 그대로 둔다.

use std::sync::Arc;
use std::sync::Mutex;

use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;

use crate::consts::monitor::MONITOR_CHANNEL_CAPACITY;
use crate::llm::ChunkDelta;
use crate::monitor::Monitor;

/// 감시로 넘기는 요청 하나. 스트림에서 새로 붙은 델타 사본만 담는다.
pub struct MonitorFeed {
    /// 감시로 보낼 델타 사본.
    pub chunk: ChunkDelta,
}

/// 표시 경로 옆에서 도는 감시 배선. 스트림 훅에서 넘기고, 감시 세션이 손으로 태스크를 정리한다.
pub struct MonitorWire {
    /// 감시 요청 채널 손.
    sender: mpsc::Sender<MonitorFeed>,

    /// 버린 요청 수 세기. 표시 경로에서 함께 쓰므로 잠금이 필요하다.
    dropped: Arc<Mutex<usize>>,
}

impl MonitorWire {
    /// 감시 체제를 채널에 이어 붙이고 감시 태스크 하나를 띄운다.
    /// 감시 태스크는 채널이 닫힐 때(손 드롭) 스스로 끝남.
    pub fn spawn<M>(mut monitor: M) -> Self
    where
        M: Monitor + Send + 'static,
    {
        let (sender, mut receiver) = mpsc::channel::<MonitorFeed>(MONITOR_CHANNEL_CAPACITY);
        let dropped = Arc::new(Mutex::new(0usize));
        tokio::spawn(async move {
            while let Some(feed) = receiver.recv().await {
                monitor.on_chunk(&feed.chunk);
            }
        });
        Self { sender, dropped }
    }

    /// 스트림 델타 하나를 감시로 넘긴다. 가득 찬 채널이면 이번 요청만 버리고 표시는 계속 감.
    pub fn send(&self, chunk: &ChunkDelta) {
        let feed = MonitorFeed {
            chunk: chunk.clone(),
        };
        match self.sender.try_send(feed) {
            // 가득 찬 채널은 감시 요청을 버린다. 표시 경로를 막지 않는 편이 사용자에게 이롭다.
            Err(TrySendError::Full(_)) => {
                *self
                    .dropped
                    .lock()
                    .unwrap_or_else(|error| error.into_inner()) += 1;
            }
            Ok(()) | Err(TrySendError::Closed(_)) => {}
        }
    }

    /// 지금까지 버린 감시 요청 수.
    #[must_use]
    pub fn dropped_count(&self) -> usize {
        *self
            .dropped
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}
