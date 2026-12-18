//! 세션 로그 이벤트 데이터 타입. 이벤트 한 줄과 교정 루프 결과만 담는 파일.

use crate::monitor::correct::error::CorrectionError;
use crate::monitor::correct::mode::CorrectionMode;
use crate::monitor::detect::DetectionCategory;

/// 교정 루프 실행 결과. 시도 회차 또는 상한 초과만 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorrectionOutcome {
    /// 전략을 적용해 끝냄. 값은 성공한 시도 회차.
    Applied(u32),

    /// 재시도 상한 초과. 사용자에게 알리고 중단함(2026-12-16 결정).
    LimitExceeded,
}

/// 교정 루프 오류를 결과로 낮춤. 상한 초과만 결과로 표현 가능.
#[must_use]
pub const fn outcome_of(error: CorrectionError) -> CorrectionOutcome {
    match error {
        CorrectionError::LimitExceeded => CorrectionOutcome::LimitExceeded,
    }
}

/// 교정 동작 모드 식별자. 모드 이름 소문자 표기(사람 문구가 아니라 열거형 이름).
#[must_use]
pub const fn mode_key(mode: CorrectionMode) -> &'static str {
    match mode {
        CorrectionMode::DetectOnly => "detect-only",
        CorrectionMode::DetectAndCorrect => "detect-and-correct",
        CorrectionMode::Off => "off",
    }
}

/// 감지 범주 식별자. 범주 이름 소문자 표기(사람 문구가 아니라 열거형 이름).
#[must_use]
pub const fn category_key(category: DetectionCategory) -> &'static str {
    match category {
        DetectionCategory::LanguageMix => "language-mix",
        DetectionCategory::LanguageDrift => "language-drift",
        DetectionCategory::CharRepetition => "char-repetition",
        DetectionCategory::ToolCallRepetition => "tool-call-repetition",
        DetectionCategory::Other => "other",
    }
}

/// 세션 이벤트 로그 한 줄. 04 세션 파일(jsonl)에 한 줄로 덧붙는 이벤트.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SessionEventLine {
    /// 이벤트 종류 식별자(`detect`·`correct`).
    pub kind: String,

    /// 감지 범주 식별자. 열거형 이름 소문자 표기.
    pub category: String,

    /// 판정 규칙 식별자. 감지 결과가 싣은 규칙 이름을 그대로 씀.
    pub rule: String,

    /// 판정 근거 값. 잘라 상한 이내로만 싣음.
    pub measured: Option<String>,

    /// 문제 원문 조각. 세션 로그에 그대로 싣고 가리기는 기록 지점이 맡음.
    pub evidence: String,

    /// 이벤트 시점의 교정 동작 모드 식별자.
    pub mode: String,

    /// 교정 시도 회차. 감지 이벤트는 없음.
    pub attempt: Option<u32>,

    /// 상한 초과 표시. 감지 이벤트는 항상 거짓.
    pub limit_exceeded: bool,
}
