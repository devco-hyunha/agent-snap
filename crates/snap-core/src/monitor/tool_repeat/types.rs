//! 도구 호출 반복 감시 데이터 타입. 정규화된 호출 키만 담는 파일.

/// 정규화된 호출 키 하나. 도구 이름과 정규화 인자 문자열을 묶음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedCall {
    /// 도구 이름.
    pub name: String,

    /// 정규화 인자 문자열. 키 비교에 씀.
    pub arguments: String,
}
