//! 점검 경로 시험용 시계 재료. 고정 시계와 시작 초 상수만 둠.
//! 점검 경로는 `Clock` 트레이트에만 의존하므로 이 시계로 전·후 시각을 맞춤.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use snap_core::tools::background::clock::Clock;

/// 고정 시계의 시작 초 값. 시험은 이 값 기준으로 전·후 시각을 맞춤.
pub const START: u64 = 1000;

/// 시험용 고정 시계. 매 읽기마다 같은 초 값을 돌려줌.
#[derive(Debug, Default)]
pub struct FixedClock {
    /// 지금 시각으로 쓰는 유닉스 초 값.
    now: AtomicU64,
}

impl FixedClock {
    /// 주어진 초 값으로 고정된 시계를 만듦.
    pub const fn new(seconds: u64) -> Self {
        Self {
            now: AtomicU64::new(seconds),
        }
    }

    /// 지금 시각 값을 한 칸 옮김. 점검 전·후 확인이 이 창구로 시각을 바꿈.
    pub fn advance_to(&self, seconds: u64) {
        self.now.store(seconds, Ordering::SeqCst);
    }
}

impl Clock for FixedClock {
    /// 고정된 초 값을 그대로 돌려줌.
    fn now_seconds(&self) -> u64 {
        self.now.load(Ordering::SeqCst)
    }
}
