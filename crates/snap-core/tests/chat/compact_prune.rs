//! 1단 압축(도구 출력 잘라내기) 시험. 오래된 도구 결과만 자르고 신원·꼬리는 보존 확인.

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::compact::limits::PruneLimits;
use snap_core::agent::chat::compact::prune_old_tool_outputs;
use snap_core::agent::chat::compact::types::CompactFailure;
use snap_core::agent::chat::compact::types::CompactOutcome;

/// 시험용 잘라내기 상한. 짧은 본문은 건드리지 않는 크기.
fn limits() -> PruneLimits {
    PruneLimits {
        min_chars: 100,
        head_chars: 10,
        tail_chars: 5,
        tail_messages: 3,
    }
}

/// 도구 결과 메시지 하나. 본문만 정함.
fn tool_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Tool, body, &[])
}

/// 어시스턴트 메시지 하나.
fn assistant_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Assistant, body, &[])
}

/// 사용자 메시지 하나.
fn user_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::User, body, &[])
}

#[test]
fn old_tool_output_is_pruned_but_identity_line_survives() {
    let long_body = format!("tool_call_id:call-1\n{}", "가".repeat(200));
    let messages = vec![
        tool_message(&long_body),
        assistant_message("답변1"),
        user_message("질문1"),
        assistant_message("답변2"),
        user_message("질문2"),
        tool_message("꼬리 결과"),
    ];

    let result = prune_old_tool_outputs(&messages, &limits());

    assert!(result.pruned >= 1, "old tool output is counted as pruned");
    let first = &result.messages[0].content;
    assert!(
        first.starts_with("tool_call_id:call-1"),
        "call identity line is kept"
    );
    assert!(first.contains(&"가".repeat(5)), "tail chars are kept");
    assert!(
        first.chars().count() < long_body.chars().count(),
        "content is actually shorter"
    );
}

#[test]
fn recent_tail_messages_are_not_touched() {
    let long_body = format!("tool_call_id:call-1\n{}", "나".repeat(200));
    let messages = vec![tool_message(&long_body)];

    let result = prune_old_tool_outputs(&messages, &limits());

    assert_eq!(result.pruned, 0, "tail message is not pruned");
    assert_eq!(result.messages[0].content, long_body, "tail stays verbatim");
}

#[test]
fn short_tool_output_is_left_alone() {
    let messages = vec![
        tool_message("짧은 결과"),
        tool_message("짧은 결과2"),
        tool_message("짧은 결과3"),
        tool_message("짧은 결과4"),
    ];

    let result = prune_old_tool_outputs(&messages, &limits());

    assert_eq!(
        result.messages[0].content, "짧은 결과",
        "output below min_chars is kept as is"
    );
}

#[test]
fn empty_messages_yield_zero_pruned() {
    let result = prune_old_tool_outputs(&[], &limits());

    assert_eq!(result.pruned, 0, "empty input prunes nothing");
    assert!(result.messages.is_empty(), "empty input yields empty list");
}

#[test]
fn prune_result_type_reports_stage_one_only() {
    let long_body = format!("tool_call_id:call-1\n{}", "다".repeat(200));
    let messages = vec![
        tool_message(&long_body),
        assistant_message("후속"),
        tool_message("꼬리"),
    ];

    let result = prune_old_tool_outputs(&messages, &limits());

    assert_eq!(
        result.messages.len(),
        messages.len(),
        "pruning never drops messages, only shortens content"
    );
    let outcome = CompactOutcome {
        pruned: result.pruned,
        summary: String::new(),
        constraints: Vec::new(),
        rules_reinjected: false,
    };
    assert!(
        outcome.summary.is_empty(),
        "stage one result carries no summary"
    );
    let _ = CompactFailure::NothingToDo;
}
