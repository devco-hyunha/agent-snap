//! 형식 상태 전이 시험. 선언 우선·`auto`만 4x 감지·텍스트 2회 연속 확정.

use snap_core::agent::FormatState;
use snap_core::agent::FormatSwitch;
use snap_core::agent::ToolCallFormat;

#[test]
fn declaration_openai_keeps_openai_without_detection() {
    let mut state = FormatState::new(ToolCallFormat::Openai, false);
    state.on_unsupported_status(400, 0);
    assert_eq!(
        state.format(),
        ToolCallFormat::Openai,
        "declared openai never switches on a status code"
    );
    assert!(
        state.switches().is_empty(),
        "declared openai records no switch"
    );
}

#[test]
fn declaration_text_keeps_text_without_detection() {
    let state = FormatState::new(ToolCallFormat::Text, false);
    assert_eq!(
        state.format(),
        ToolCallFormat::Text,
        "declared text starts in text format"
    );
    assert!(
        state.switches().is_empty(),
        "declared text records no switch"
    );
}

#[test]
fn declaration_auto_starts_openai() {
    let state = FormatState::new(ToolCallFormat::Auto, false);
    assert_eq!(
        state.format(),
        ToolCallFormat::Openai,
        "auto starts in openai format before any detection"
    );
}

#[test]
fn auto_switches_on_status_code_and_records_detect() {
    let mut state = FormatState::new(ToolCallFormat::Auto, false);
    state.on_unsupported_status(400, 2);
    assert_eq!(
        state.format(),
        ToolCallFormat::Text,
        "auto switches to text on a status code"
    );
    assert_eq!(
        state.switches(),
        &[FormatSwitch::Detect {
            round: 2,
            code: 400
        }],
        "detect switch carries round and code"
    );
}

#[test]
fn one_text_answer_is_candidate_only() {
    let mut state = FormatState::new(ToolCallFormat::Auto, false);
    state.mark_text_candidate(0);
    assert_eq!(
        state.format(),
        ToolCallFormat::Openai,
        "one text answer keeps openai and only marks the candidate"
    );
    assert!(
        state.switches().is_empty(),
        "one text answer records no switch"
    );
}

#[test]
fn second_text_answer_confirms_switch() {
    let mut state = FormatState::new(ToolCallFormat::Auto, false);
    state.mark_text_candidate(0);
    state.mark_text_candidate(1);
    assert_eq!(
        state.format(),
        ToolCallFormat::Text,
        "two consecutive text answers confirm the switch"
    );
    assert_eq!(
        state.switches(),
        &[FormatSwitch::ConsecutiveText { round: 1 }],
        "consecutive switch carries the round"
    );
}

#[test]
fn tool_call_breaks_text_streak() {
    let mut state = FormatState::new(ToolCallFormat::Auto, false);
    state.mark_text_candidate(0);
    state.mark_tool_call();
    state.mark_text_candidate(1);
    assert_eq!(
        state.format(),
        ToolCallFormat::Openai,
        "a tool call between text answers breaks the streak"
    );
    assert!(
        state.switches().is_empty(),
        "broken streak records no switch"
    );
}

#[test]
fn prior_candidate_confirms_at_start() {
    let state = FormatState::new(ToolCallFormat::Auto, true);
    assert_eq!(
        state.format(),
        ToolCallFormat::Text,
        "auto with a prior text candidate starts in text format"
    );
    assert_eq!(
        state.switches(),
        &[FormatSwitch::ConsecutiveText { round: 0 }],
        "prior candidate carries the confirmation switch"
    );
}

#[test]
fn declaration_ignores_prior_candidate() {
    let state = FormatState::new(ToolCallFormat::Openai, true);
    assert_eq!(
        state.format(),
        ToolCallFormat::Openai,
        "declared openai ignores the prior text candidate"
    );
    assert!(
        state.switches().is_empty(),
        "declared openai records no switch from a candidate"
    );
}
