//! 범주별 교정 전략 선택. 감지 범주로 이어 쓰기·재생성·샘플링·반복 지적을 고름.
//! 설정(`MonitorStrategySettings`)이 있으면 그 값, 없으면 기본 전략. 재시도는 `CorrectionLoop`가 맡음.
//! 전략 종류 열거형 `CorrectionStrategy`은 형제 파일 `types`가 담음.

use crate::config::MonitorStrategySettings;
use crate::monitor::detect::DetectionCategory;

use super::types::CorrectionStrategy;

/// 감지 범주에서 교정 전략 하나를 고름. 설정 값이 있으면 그 값, 없으면 기본 전략.
#[must_use]
pub fn category_strategy(
    category: DetectionCategory,
    settings: &MonitorStrategySettings,
) -> CorrectionStrategy {
    let name = match category {
        DetectionCategory::LanguageMix => &settings.language_mix,
        DetectionCategory::LanguageDrift => &settings.language_drift,
        DetectionCategory::CharRepetition => &settings.repetition,
        DetectionCategory::ToolCallRepetition | DetectionCategory::Other => &settings.tool_repeat,
    };
    strategy_of_name(name).unwrap_or_else(|| default_strategy(category))
}

/// 전략 이름에서 전략 하나를 고름. 목록 밖 이름은 없음(검증에서 거름).
#[must_use]
pub fn strategy_of_name(name: &str) -> Option<CorrectionStrategy> {
    match name {
        "continuation" => Some(CorrectionStrategy::Continuation),
        "regenerate" => Some(CorrectionStrategy::Regenerate),
        "sampling" => Some(CorrectionStrategy::Sampling),
        "repetition_critique" => Some(CorrectionStrategy::RepetitionCritique),
        _ => None,
    }
}

/// 범주별 기본 전략. 설정에 값이 없을 때 쓰는 정본.
#[must_use]
pub const fn default_strategy(category: DetectionCategory) -> CorrectionStrategy {
    match category {
        // 언어 감시: 깨끗한 지점까지 자르고 교정 지시를 붙여 이어 쓰기.
        DetectionCategory::LanguageMix | DetectionCategory::LanguageDrift => {
            CorrectionStrategy::Continuation
        }
        // 글자 반복: 교정 지시를 붙여 다시 생성.
        DetectionCategory::CharRepetition => CorrectionStrategy::Regenerate,
        // 도구 호출 반복·기타: 반복 지적 메시지를 넣고 다시 돌림.
        DetectionCategory::ToolCallRepetition | DetectionCategory::Other => {
            CorrectionStrategy::RepetitionCritique
        }
    }
}
