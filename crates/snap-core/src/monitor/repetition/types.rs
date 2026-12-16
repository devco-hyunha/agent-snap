//! 글자 반복 감시 데이터 타입. 반복 후보와 후보 묶음만 담는 파일.

/// 반복 후보 하나. 감지 판단에는 쓰지 않고 근거로 남기는 값.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepetitionCandidate {
    /// 후보가 든 원문 구간 시작 문자 위치.
    pub start: usize,

    /// 후보가 든 원문 구간 끝 문자 위치(미만).
    pub end: usize,

    /// 반복 단위 문자.
    pub unit: String,

    /// 단위 문자가 이어진 횟수.
    pub count: usize,

    /// 반복 판정에 쓴 길이. 이어진 글자 수 또는 묶음 반복 횟수.
    pub length: usize,
}
