//! 감시 태스크 처리 완료 동기화 손.
//! 스트림 수신 직후 이미 보낸 델타 사본이 감시 태스크에서 모두 처리될 때까지 결정적으로 기다림.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use tokio::sync::Notify;

/// 감시 태스크의 송신·처리 번호와 종료 표시를 공유하는 손.
#[derive(Clone, Default)]
pub struct MonitorSync {
    /// 채널에 넣은 누적 델타 수.
    sent: Arc<AtomicU64>,
    /// 감시 태스크가 처리를 마친 누적 델타 수.
    done: Arc<AtomicU64>,
    /// 감시 태스크 종료 여부.
    closed: Arc<AtomicBool>,
    /// 처리 완료 또는 종료 알림.
    notify: Arc<Notify>,
}

impl MonitorSync {
    /// 새 동기화 손을 만듦.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 델타 하나가 채널에 들어갔음을 기록함.
    pub fn mark_sent(&self) {
        self.sent.fetch_add(1, Ordering::Release);
    }

    /// 감시 태스크가 델타 하나 처리를 마쳤음을 알림.
    pub fn mark_done(&self) {
        self.done.fetch_add(1, Ordering::Release);
        self.notify.notify_waiters();
    }

    /// 감시 태스크가 끝났음을 알려 대기자 잠금을 푼다.
    pub fn mark_closed(&self) {
        self.closed.store(true, Ordering::Release);
        self.notify.notify_waiters();
    }

    /// 지금까지 보낸 델타가 모두 처리되거나 감시 태스크가 끝날 때까지 기다림.
    pub async fn wait_caught_up(&self) {
        let target = self.sent.load(Ordering::Acquire);
        loop {
            let notified = self.notify.notified();
            tokio::pin!(notified);
            // 조건 검사 전에 대기자 큐에 등록해 로스트 웨이크업 데드락을 방지함.
            notified.as_mut().enable();
            if self.done.load(Ordering::Acquire) >= target || self.closed.load(Ordering::Acquire) {
                return;
            }
            notified.await;
        }
    }
}
