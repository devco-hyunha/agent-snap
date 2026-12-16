//! 언어 이탈 감시 데이터 타입. 비율 측정 결과만 담는 파일.

/// 서술 문장의 문자 체계 비율 측정 결과 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftRatio {
    /// 비율을 잰 기준 문자 수. 짧은 줄·대문자는 세지 않음.
    pub measured: usize,

    /// 기준 밖 문자 수(대상 언어 체계 밖 문자).
    pub outside: usize,
}
