//! 재생성 전략. 감지 범주·근거 값으로 교정 지시 문구를 고름.

use crate::consts::monitor::CORRECTION_MEASURED_MAX_CHARS;
use crate::locale::monitor::CORRECTION_INSTRUCTION_CHAR_REPETITION;
use crate::locale::monitor::CORRECTION_INSTRUCTION_LANGUAGE_DRIFT;
use crate::locale::monitor::CORRECTION_INSTRUCTION_LANGUAGE_MIX;
use crate::locale::monitor::CORRECTION_INSTRUCTION_OTHER;
use crate::locale::monitor::CORRECTION_INSTRUCTION_TOOL_REPEAT;
use crate::monitor::correct::strategies::types::RegeneratePlan;
use crate::monitor::detect::DetectionCategory;

/// 교정 지시만 담아 다시 생성할 계획을 만들어 돌려줌.
/// 범주별 문구를 `locale/`에서 고르고, 근거 값(`measured`)은 지시 뒤에 붙임.
#[must_use]
pub fn regenerate_plan(category: DetectionCategory, measured: Option<&str>) -> RegeneratePlan {
    let instruction = match category {
        DetectionCategory::LanguageMix => CORRECTION_INSTRUCTION_LANGUAGE_MIX,
        DetectionCategory::LanguageDrift => CORRECTION_INSTRUCTION_LANGUAGE_DRIFT,
        DetectionCategory::CharRepetition => CORRECTION_INSTRUCTION_CHAR_REPETITION,
        DetectionCategory::ToolCallRepetition => CORRECTION_INSTRUCTION_TOOL_REPEAT,
        DetectionCategory::Other => CORRECTION_INSTRUCTION_OTHER,
    };
    RegeneratePlan {
        instruction: with_measured(instruction, measured),
    }
}

/// 교정 지시 뒤에 근거 값이 있으면 함께 붙임. 근거 값이 없으면 지시만.
fn with_measured(instruction: &str, measured: Option<&str>) -> String {
    match measured {
        Some(value) if !value.is_empty() => {
            let clipped = value
                .chars()
                .take(CORRECTION_MEASURED_MAX_CHARS)
                .collect::<String>();
            format!("{instruction} ({clipped})")
        }
        _ => instruction.to_owned(),
    }
}
