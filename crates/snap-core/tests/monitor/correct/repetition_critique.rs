//! 반복 지적 전략 시험. 메시지 역할·본문 조립·근거 값 상한을 확인.

use snap_core::consts::monitor::CORRECTION_MEASURED_MAX_CHARS;
use snap_core::locale::monitor::CORRECTION_REPETITION_FEEDBACK;
use snap_core::locale::monitor::CORRECTION_REPETITION_MEASURED_PREFIX;
use snap_core::monitor::critique_message;

/// 원문 조각과 근거 값이 모두 본문에 들어가는지 확인.
#[test]
fn evidence_and_measured_both_go_into_message() {
    let message = critique_message("한자 漢字가 섞였습니다", Some("60/100"));

    assert!(
        message.content.contains("한자 漢字가 섞였습니다"),
        "원문 조각이 본문에 듦"
    );
    assert!(message.content.contains("60/100"), "근거 값이 본문에 듦");
    assert!(
        message
            .content
            .contains(CORRECTION_REPETITION_FEEDBACK.as_str()),
        "교정 지시 문구가 본문에 듦"
    );
}

/// 메시지 역할이 사용자인지 확인.
#[test]
fn message_uses_user_role() {
    let message = critique_message("반복됩니다", None);

    assert_eq!(message.role, "user", "역할은 사용자");
}

/// 원문 조각이 없어도 교정 지시만 싣는지 확인.
#[test]
fn empty_evidence_keeps_instruction_only() {
    let message = critique_message("", None);

    assert_eq!(
        message.content, CORRECTION_REPETITION_FEEDBACK,
        "빈 재료면 교정 지시만"
    );
}

/// 빈 근거 값은 본문에 넣지 않는지 확인.
#[test]
fn empty_measured_is_dropped() {
    let message = critique_message("반복됩니다", Some(""));

    assert!(
        !message
            .content
            .contains(CORRECTION_REPETITION_MEASURED_PREFIX.as_str()),
        "빈 근거 값은 접두 문구도 넣지 않음"
    );
}

/// 근거 값이 길면 상한에서 잘려 싣는지 확인.
#[test]
fn long_measured_value_is_clipped() {
    let long = "가".repeat(CORRECTION_MEASURED_MAX_CHARS + 20);
    let message = critique_message("반복됩니다", Some(&long));

    let clipped = "가".repeat(CORRECTION_MEASURED_MAX_CHARS);
    assert!(
        message.content.contains(&clipped),
        "상한까지의 근거 값이 듦"
    );
    assert!(
        !message
            .content
            .contains(&"가".repeat(CORRECTION_MEASURED_MAX_CHARS + 1)),
        "상한을 넘긴 근거 값은 싣지 않음"
    );
}
