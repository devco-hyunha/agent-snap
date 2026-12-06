//! 백그라운드 전환 조건 판정. 조건 3종만 참이고, 그 밖에는 참이 아님(자동 전환 금지).

use crate::tools::background::state::TransitionReason;

/// 모델이 보내는 백그라운드 요청 칸. 세 칸 중 하나만 참이면 전환 조건이 됨.
#[derive(Debug, Clone, Copy, Default)]
pub struct BackgroundRequest {
    /// 실행 기한을 넘길 것이 자명함.
    pub predicted_over_deadline: bool,

    /// 사용자가 백그라운드를 명시함.
    pub explicit_background: bool,

    /// 사용자가 지시함.
    pub user_directive: bool,
}

impl BackgroundRequest {
    /// 요청에 실린 전환 이유. 참인 칸이 여러 개면 예측·명시·지시 순으로 하나만 밝힘.
    pub(crate) fn reason(self) -> Option<TransitionReason> {
        if self.predicted_over_deadline {
            return Some(TransitionReason::DeadlinePredicted);
        }
        if self.explicit_background {
            return Some(TransitionReason::Explicit);
        }
        if self.user_directive {
            return Some(TransitionReason::UserDirective);
        }
        None
    }
}
