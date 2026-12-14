//! 압축 임계치 타입(결정 79). 판정 로직은 `threshold`, 클램프는 `config/validate/values/normalize`.

/// 사용자 설정 압축 임계치. 두 값 중 더 이른 값(OR) 기준으로 판정.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactThreshold {
    /// 창 대비 사용률 퍼센트(1~90 정수, 상한 초과분은 90으로 클램프됨).
    pub percent: u64,

    /// 토큰 절대값 기준(1 이상 정수).
    pub tokens: u64,
}

/// 미리 압축 판정 결과. 어느 기준이 탔는지를 함께 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThresholdVerdict {
    /// 임계치 도달로 미리 압축이 필요하면 참.
    pub needed: bool,

    /// 지금 대화가 넘은 토큰 추정값.
    pub tokens: u64,

    /// 둘 기준 중 지금 적용된 압축 기준 토큰 수(더 이른 값).
    pub effective_limit: u64,
}
