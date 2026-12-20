//! 세션 로그 식별자 표기. 모드·범주 이름 소문자 표기만 맡는 파일.
//! 표기 값은 로그 행 필드 식별자로 쓰는 고정 문자열(사람 문구가 아님).

use crate::monitor::correct::mode::CorrectionMode;
use crate::monitor::detect::DetectionCategory;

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
