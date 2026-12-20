//! 감지 끊기 표시. 자동 모드 감지가 세우고 재요청 감싼기가 읽는 공유 깃발.
//! 표시와 함께 감지 결과도 싣는다(재요청 요청 재조립 입력).

use std::sync::Mutex;

use crate::monitor::detect::DetectionHit;

/// 감지 끊기 표시 하나. 한 번 서면 내리지 않음.
#[derive(Default)]
pub struct BreakFlag {
    /// 표시 값과 감지 결과. 잠금이 깨져도 안을 그대로 씀.
    state: Mutex<Option<Box<DetectionHit>>>,
}

impl BreakFlag {
    /// 빈 표시 하나로 깃발을 만듦.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(None),
        }
    }

    /// 끊기 표시와 감지 결과를 세움. 이미 서 있어도 그대로 둠(첫 감지가 정본).
    pub fn raise(&self, hit: DetectionHit) {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if state.is_none() {
            *state = Some(Box::new(hit));
        }
    }

    /// 끊기 표시가 서 있는지 확인.
    #[must_use]
    pub fn raised(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .is_some()
    }

    /// 세운 감지 결과를 복사해 꺼냄. 표시가 없으면 없음.
    #[must_use]
    pub fn hit(&self) -> Option<DetectionHit> {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_deref()
            .cloned()
    }
}
