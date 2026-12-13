//! 제약 레지스트리 시험. 사용자 지시·승인·금지를 요약 파이프라인 밖에서 보존 확인(결정 71 코어 2).
//! 마커 목록은 로케일 키(한국어·영어)를 주입해 언어별 문구 처리 경로를 함께 확인.

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::locale::compact::COMPACT_CONSTRAINT_MARKERS;
use snap_core::locale::en::compact::COMPACT_CONSTRAINT_MARKERS as EN_MARKERS;

/// 사용자 메시지 하나.
fn user_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::User, body, &[])
}

/// 도구 결과 메시지 하나. 제약 후보에서 제외돼야 함.
fn tool_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Tool, body, &[])
}

#[test]
fn user_instruction_lines_are_collected() {
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        user_message("커밋은 금지야"),
        user_message("승인 없이 진행하지 마"),
        user_message("평범한 질문입니다"),
    ];

    registry.collect_from(&messages, &COMPACT_CONSTRAINT_MARKERS);

    assert_eq!(registry.len(), 2, "instruction lines are collected");
    assert_eq!(registry.entries()[0].text, "커밋은 금지야");
    assert_eq!(registry.entries()[1].text, "승인 없이 진행하지 마");
}

#[test]
fn duplicate_constraints_are_collected_once() {
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        user_message("푸시는 금지"),
        user_message("다른 질문"),
        user_message("푸시는 금지"),
    ];

    registry.collect_from(&messages, &COMPACT_CONSTRAINT_MARKERS);

    assert_eq!(registry.len(), 1, "same constraint is kept once");
}

#[test]
fn tool_output_is_not_a_constraint_source() {
    let mut registry = ConstraintRegistry::new();
    let messages = vec![tool_message("명령 실행 결과: 커밋 금지 규칙이 나왔음")];

    registry.collect_from(&messages, &COMPACT_CONSTRAINT_MARKERS);

    assert!(
        registry.is_empty(),
        "tool output does not feed the constraint registry"
    );
}

#[test]
fn empty_registry_reports_empty() {
    let registry = ConstraintRegistry::new();

    assert!(registry.is_empty(), "new registry is empty");
    assert_eq!(registry.len(), 0, "new registry has no entries");
}

#[test]
fn english_markers_collect_english_instruction_lines() {
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        user_message("never push without approval"),
        user_message("this is just a question"),
    ];

    registry.collect_from(&messages, &EN_MARKERS);

    assert_eq!(
        registry.len(),
        1,
        "english marker line is collected as a constraint"
    );
    assert_eq!(
        registry.entries()[0].text,
        "never push without approval",
        "original line text is kept verbatim"
    );
}

#[test]
fn empty_marker_list_collects_nothing() {
    let mut registry = ConstraintRegistry::new();
    let messages = vec![user_message("커밋은 금지야"), user_message("never push")];

    registry.collect_from(&messages, &[]);

    assert!(
        registry.is_empty(),
        "no markers means no constraint candidates"
    );
}
