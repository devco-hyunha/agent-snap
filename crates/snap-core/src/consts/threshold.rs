//! 압축 임계치 상수(결정 79). 기본값·범위만 두고 판정 로직은 `agent/chat/threshold`.

/// 압축 임계 퍼센트 기본값. 창 대비 사용률 80%에서 미리 압축.
pub const DEFAULT_COMPACT_THRESHOLD_PERCENT: u64 = 80;

/// 압축 임계 퍼센트 최소. 0은 허용하지 않음.
pub const THRESHOLD_PERCENT_MIN: u64 = 1;

/// 압축 임계 퍼센트 상한. 넘는 값은 거부하지 않고 90으로 강제 클램프(결정 79).
pub const THRESHOLD_PERCENT_MAX: u64 = 90;

/// 압축 임계 토큰 수치 기본값. 없으면 임계 없음(퍼센트만 기준).
pub const DEFAULT_COMPACT_THRESHOLD_TOKENS: u64 = 40_000;

/// 압축 임계 토큰 최소. 0은 허용하지 않음.
pub const THRESHOLD_TOKENS_MIN: u64 = 1;
