//! 언어 혼합 감시 데이터 타입. 대상 언어 밖 문자 구간만 담는 파일.

/// 대상 언어 문장 안의 한자·가나 구간 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixedSpan {
    /// 구간 시작 문자 위치.
    pub start: usize,

    /// 구간 끝 문자 위치(미만).
    pub end: usize,

    /// 구간 안의 대상 언어 밖 문자.
    pub text: String,
}
