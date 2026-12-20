//! 교정 상한 초과 표시. 감시 태스크가 세우고 감시 밖(콜백·표시 경로)이 읽는 공유 깃발.

use std::sync::Mutex;

/// 상한 초과 표시 하나. 한 번 서면 내리지 않음(알리고 중단이 정본 동작).
#[derive(Default)]
pub struct LimitExceededFlag {
    /// 초과 표시 값. 잠금이 깨져도 안을 그대로 씀.
    raised: Mutex<bool>,
}

impl LimitExceededFlag {
    /// 빈 표시 하나로 깃발을 만듦.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            raised: Mutex::new(false),
        }
    }

    /// 상한 초과 표시를 남김. 이미 서 있어도 그대로 둠.
    pub fn raise(&self) {
        *self
            .raised
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = true;
    }

    /// 상한 초과가 한 번이라도 일어났는지 확인.
    #[must_use]
    pub fn raised(&self) -> bool {
        *self
            .raised
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}
