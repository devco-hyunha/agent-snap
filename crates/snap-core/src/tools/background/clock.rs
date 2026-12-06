//! 백그라운드 점검 시각 재료. 지금 시각을 초 단위로 돌려주는 창구.
//! 제품 구현은 시스템 시계 하나고, 시험 시계는 시험 트리에 따로 둠.

use std::time::SystemTime;
use std::time::UNIX_EPOCH;

/// 지금 시각을 초 단위로 돌려주는 창구. 점검 시각 계산이 이 트레이트에만 의존.
pub trait Clock: Send + Sync {
    /// 현재 시각의 유닉스 초 값.
    fn now_seconds(&self) -> u64;
}

/// 시스템 시각 시계. 점검 시각 계산의 기본 재료.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock;

impl Default for SystemClock {
    /// 기본 시스템 시계. 담는 값이 없는 빈 구조체.
    fn default() -> Self {
        Self
    }
}

impl Clock for SystemClock {
    /// 시스템 시각의 유닉스 초 값. 시계 오류는 0으로 낮춤(다음 점검에서 다시 계산됨).
    fn now_seconds(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|span| span.as_secs())
            .unwrap_or_default()
    }
}
