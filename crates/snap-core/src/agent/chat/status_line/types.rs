//! 상태 라인 재료 타입. 조립 로직은 형제 파일 `mod.rs`(상태 라인 표시 조립)가 맡음.

/// 상태 라인 입력 재료. 턴이 끝날 때마다 호출부가 새로 채워 넘긴다(턴 단위 갱신).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLineInput {
    /// 현재 모델 이름. 없으면 상태 라인을 숨김.
    pub model_name: Option<String>,

    /// 창 한도(사용률 분모). 0이면 숨김.
    pub context_window: u64,

    /// 지금 대화가 넘은 토큰 추정값.
    pub used_tokens: u64,

    /// 미리 압축이 필요하면 참(임계 경고 표시).
    pub threshold_reached: bool,
}

/// 조립된 상태 라인 한 줄. 값이 없어 숨길 때는 `hidden`이 참.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLine {
    /// 보여 줄 한 줄 문구(로케일 키 형식). 숨길 때는 빈 문자열.
    pub text: String,

    /// 사용률 퍼센트(창 대비, 내림). 창이 없으면 0.
    pub used_percent: u64,

    /// 임계 경고 표시 여부.
    pub warning: bool,

    /// 값이 없어 숨긴 상태이면 참.
    pub hidden: bool,
}
