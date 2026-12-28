//! 감시 태스크 배선. 스트림 델타를 채널로 넘겨 별도 태스크에서 감시하고, 표시 경로는 그대로 감.

use std::sync::Arc;
use std::sync::Mutex;

use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;

use crate::consts::monitor::MONITOR_CHANNEL_CAPACITY;
use crate::llm::ChunkDelta;
use crate::monitor::Monitor;
use crate::monitor::task_handle::MonitorFeed;
use crate::monitor::task_handle::MonitorTaskHandle;
use crate::monitor::task_sync::MonitorSync;

/// 표시 경로 옆에서 도는 감시 배선. 스트림 훅에서 넘기고, 감시 세션이 손으로 태스크를 정리.
pub struct MonitorWire {
    /// 감시 요청 채널 손.
    sender: mpsc::Sender<MonitorFeed>,
    /// 버린 요청 수 세기. 표시 경로에서 함께 쓰므로 잠금 필요.
    dropped: Arc<Mutex<usize>>,
    /// 이미 보낸 델타의 처리 완료를 기다리는 동기화 손.
    sync: MonitorSync,
}

impl MonitorWire {
    /// 감시 체제를 채널에 이어 붙이고 감시 태스크 하나를 띄움.
    pub fn spawn<M>(monitor: M) -> Self
    where
        M: Monitor + Send + 'static,
    {
        let (wire, _task) = Self::spawn_tracked(monitor);
        wire
    }

    /// 감시 태스크 완료 대기 손과 함께 감시 배선을 띄움.
    pub fn spawn_tracked<M>(mut monitor: M) -> (Self, MonitorTaskHandle)
    where
        M: Monitor + Send + 'static,
    {
        let (sender, mut receiver) = mpsc::channel::<MonitorFeed>(MONITOR_CHANNEL_CAPACITY);
        let dropped = Arc::new(Mutex::new(0usize));
        let sync = MonitorSync::new();
        let task_sync = sync.clone();
        let handle = tokio::spawn(async move {
            while let Some(feed) = receiver.recv().await {
                monitor.on_chunk(&feed.chunk);
                task_sync.mark_done();
            }
            task_sync.mark_closed();
        });
        let wire = Self {
            sender,
            dropped,
            sync,
        };
        (wire, MonitorTaskHandle::new(handle))
    }

    /// 이미 보낸 델타의 처리 완료를 기다릴 동기화 손 복제.
    #[must_use]
    pub fn sync_handle(&self) -> MonitorSync {
        self.sync.clone()
    }

    /// 스트림 델타 하나를 감시로 넘김. 가득 찬 채널이면 이번 요청만 버리고 표시는 계속 감.
    pub fn send(&self, chunk: &ChunkDelta) {
        let feed = MonitorFeed {
            chunk: chunk.clone(),
        };
        match self.sender.try_send(feed) {
            Ok(()) => self.sync.mark_sent(),
            // 가득 찬 채널은 감시 요청을 버림. 표시 경로를 막지 않는 편이 사용자에게 이롭음.
            Err(TrySendError::Full(_)) => {
                *self
                    .dropped
                    .lock()
                    .unwrap_or_else(|error| error.into_inner()) += 1;
            }
            Err(TrySendError::Closed(_)) => {}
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

    /// 버린 요청 수 세기 공유 손. 배선 밖(표시 경로 등)에서 같은 세기를 읽을 때 씀.
    #[must_use]
    pub fn shared(&self) -> Arc<Mutex<usize>> {
        Arc::clone(&self.dropped)
    }
}
