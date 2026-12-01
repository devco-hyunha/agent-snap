//! 모델 수정이 바꿀 칸만 담는 타입. `None`은 그 칸을 그대로 둠.

/// 모델 수정이 바꿀 칸의 묶음. `None`이면 건드리지 않음.
#[derive(Debug, Default)]
pub struct ModelChanges {
    /// 서버에 보낼 모델 식별 값.
    pub id: Option<String>,
    /// 맥락 토큰 한도. 검증은 저장 직전 `check_config`.
    pub context_window: Option<u64>,
    /// 생각 강도 값. 검증은 저장 직전 `check_config`.
    pub reasoning: Option<String>,
    /// 도구 호출 형식 값. 검증은 저장 직전 `check_config`.
    pub tool_call_form: Option<String>,
}
