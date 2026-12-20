//! 상한 초과 알림. 조각마다 초과 표시를 확인하고 한 번만 문구를 보여 줌.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::locale::monitor::CORRECTION_LIMIT_EXCEEDED;
use snap_core::monitor::LimitExceededFlag;

/// 상한 초과 표시 감시 손. 표시 경로에서 조각마다 확인하고, 한 번 서면 문구를 한 번 보여 줌.
/// 필드 공개는 시험에서 초과 표시 세우기·1회 출력 확인에 쓴다(제품 조립은 이 구조체가 맡음).
pub struct LimitNotice {
    /// 감시 태스크가 세우는 초과 표시.
    pub limit: Arc<LimitExceededFlag>,

    /// 이미 보여 주었는지 표시. 알림은 한 번만.
    pub shown: Arc<Mutex<bool>>,
}

impl LimitNotice {
    /// 초과 표시가 서 있고 아직 안 보여 줬으면 로케일 문구를 한 번 보여 줌.
    /// 이번 호출에서 보여 주었는지 참(알림 1회 행동을 밖에서 확인용).
    pub fn check(&self) -> bool {
        let mut shown = self.shown.lock().unwrap_or_else(|error| error.into_inner());
        if !*shown && self.limit.raised() {
            println!("{CORRECTION_LIMIT_EXCEEDED}");
            *shown = true;
            return true;
        }
        false
    }
}
