//! 압축 직전 재주입 판정. 압축 파이프라인이 시작되기 전에 지시 재주입이 필요한지 정한다.
//! 지시 파일 색인·본문은 압축 대상 대화에서 빠지고(결정 71 재주입),
//! 압축 직전에 다시 싣기 때문에 이 판정의 대상이 된다.

/// 재주입 판정 입력. 지금 요청에 지시 텍스트가 싣혀 있는지와 압축 여부를 받음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReinjectCheck {
    /// 지금 전송 맥락에 지시 텍스트가 싣혀 있는지.
    pub instructions_present: bool,
}

/// 압축 직전 지시 재주입이 필요한지.
/// 지시가 싣혀 있지 않으면 압축 여부와 무관하게 필요(재주입 창구).
#[must_use]
pub const fn needs_reinjection(check: &ReinjectCheck) -> bool {
    !check.instructions_present
}
