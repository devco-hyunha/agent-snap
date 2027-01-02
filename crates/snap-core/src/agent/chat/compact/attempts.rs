//! 요약 압축 반복 제어. 고정 상한 3회 + 초과 뒤 백오프.
//! 상한 판정과 백오프 대기 조건 계산만 맡고, 재시도 실행은 파이프라인이 맡음.

use crate::consts::compact::COMPACT_BACKOFF_MULTIPLIER;
use crate::consts::compact::COMPACT_MAX_ATTEMPTS;

/// 반복 제어 상태. 시도 횟수와 직전 압축 시점의 대화 규모를 함께 들고 다님.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AttemptState {
    /// 요약 압축을 시도한 횟수.
    attempts: u32,

    /// 직전 시도 때의 압축 대상 메시지 수. 백오프 기준점.
    last_size: usize,
}

impl AttemptState {
    /// 시도 0회인 상태.
    pub const fn new() -> Self {
        Self {
            attempts: 0,
            last_size: 0,
        }
    }

    /// 현재 시도 횟수.
    #[must_use]
    pub const fn attempts(&self) -> u32 {
        self.attempts
    }

    /// 지금 요약을 시도해도 되는지. 상한 이하이면 참.
    #[must_use]
    pub const fn allowed(&self) -> bool {
        self.attempts < COMPACT_MAX_ATTEMPTS
    }

    /// 요약 시도 1회를 기록함. 규모는 그 시점의 압축 대상 메시지 수.
    pub fn record_attempt(&mut self, size: usize) {
        self.attempts = self.attempts.saturating_add(1);
        self.last_size = size;
    }

    /// 상한 초과 뒤 다음 시도가 가능한지. 대화가 직전 규모보다 백오프 배수만큼 더 컸을 때만 참.
    #[must_use]
    pub fn backoff_passed(&self, current_size: usize) -> bool {
        let required = self.last_size.saturating_mul(COMPACT_BACKOFF_MULTIPLIER);
        current_size >= required
    }

    /// 상한 초과 후 재시도 판정. 백오프 조건을 통과해야 참.
    #[must_use]
    pub fn may_retry(&self, current_size: usize) -> bool {
        self.allowed() || self.backoff_passed(current_size)
    }
}
