//! 임시 상태 문서 내용 타입. 필드만 담고 로직은 두지 않음.

/// 재개 기준점으로 남길 상태 한 건(결정 72).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionState {
    /// 현재 모델 이름(표시용).
    pub model_name: String,

    /// 현재 모델 맥락 토큰 한도(결정 20).
    pub context_window: u64,

    /// 직전 압축 결과 요약. 압축하지 않았으면 빈 문자열.
    pub summary: String,

    /// 제약 레지스트리 행 목록. 원문 그대로.
    pub constraints: Vec<String>,
}
