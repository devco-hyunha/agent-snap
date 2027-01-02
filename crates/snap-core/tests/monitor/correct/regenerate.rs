//! 재생성 전략 시험. 범주별 교정 지시 고르기와 근거 값 붙이기를 확인.

use snap_core::locale::monitor::CORRECTION_INSTRUCTION_CHAR_REPETITION;
use snap_core::locale::monitor::CORRECTION_INSTRUCTION_LANGUAGE_DRIFT;
use snap_core::locale::monitor::CORRECTION_INSTRUCTION_LANGUAGE_MIX;
use snap_core::locale::monitor::CORRECTION_INSTRUCTION_OTHER;
use snap_core::locale::monitor::CORRECTION_INSTRUCTION_TOOL_REPEAT;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::regenerate_plan;

/// 범주마다 `locale/` 문구가 하나씩 고쳐지는지 확인.
#[test]
fn each_category_picks_its_own_instruction() {
    let cases = [
        (
            DetectionCategory::LanguageMix,
            CORRECTION_INSTRUCTION_LANGUAGE_MIX,
        ),
        (
            DetectionCategory::LanguageDrift,
            CORRECTION_INSTRUCTION_LANGUAGE_DRIFT,
        ),
        (
            DetectionCategory::CharRepetition,
            CORRECTION_INSTRUCTION_CHAR_REPETITION,
        ),
        (
            DetectionCategory::ToolCallRepetition,
            CORRECTION_INSTRUCTION_TOOL_REPEAT,
        ),
        (DetectionCategory::Other, CORRECTION_INSTRUCTION_OTHER),
    ];

    for (category, expected) in cases {
        let plan = regenerate_plan(category, None);
        assert_eq!(plan.instruction, expected, "범주 {category:?}의 지시 문구");
    }
}

/// 근거 값이 있으면 지시 뒤에 붙는지 확인.
#[test]
fn measured_value_is_appended_to_instruction() {
    let plan = regenerate_plan(DetectionCategory::LanguageDrift, Some("9/10"));

    assert!(
        plan.instruction
            .starts_with(CORRECTION_INSTRUCTION_LANGUAGE_DRIFT.as_str()),
        "지시 문구가 앞에 남음"
    );
    assert!(
        plan.instruction.ends_with("(9/10)"),
        "근거 값이 괄호로 뒤에 붙음"
    );
}

/// 근거 값이 없거나 빈 값이면 지시만 싣는지 확인.
#[test]
fn missing_or_empty_measured_keeps_instruction_only() {
    let none = regenerate_plan(DetectionCategory::CharRepetition, None);
    let empty = regenerate_plan(DetectionCategory::CharRepetition, Some(""));

    assert_eq!(
        none.instruction, CORRECTION_INSTRUCTION_CHAR_REPETITION,
        "근거 값이 없으면 지시만"
    );
    assert_eq!(
        empty.instruction, CORRECTION_INSTRUCTION_CHAR_REPETITION,
        "빈 근거 값도 지시만"
    );
}

/// 근거 값이 길면 상한에서 잘려 붙는지 확인.
#[test]
fn long_measured_value_is_clipped() {
    use snap_core::consts::monitor::CORRECTION_MEASURED_MAX_CHARS;

    let long = "1".repeat(CORRECTION_MEASURED_MAX_CHARS + 20);
    let plan = regenerate_plan(DetectionCategory::Other, Some(&long));

    let clipped = "1".repeat(CORRECTION_MEASURED_MAX_CHARS);
    assert_eq!(
        plan.instruction,
        format!("{CORRECTION_INSTRUCTION_OTHER} ({clipped})"),
        "근거 값은 상한에서 잘려 붙음"
    );
}
