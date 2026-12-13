//! 2단 압축 파이프라인 시험. 1단→요약 순서, 보존 목록, 상한·폴백, 원본 불변 확인(AC 1).
//! 요약 생성은 주입 클로저로 대체하고 네트워크는 쓰지 않음.

use snap_core::agent::RecordedMessage;
use snap_core::agent::RecordedToolCall;
use snap_core::agent::Role;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact::pipeline::compact_pipeline;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use snap_core::agent::chat::compact::types::CompactFailure;
use snap_core::agent::chat::compact::types::CompactOutcome;
use snap_core::consts::defaults::DEFAULT_CONTEXT_WINDOW;

/// 템플릿 형식의 요약 응답.
fn good_summary() -> String {
    let sections: Vec<String> = TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용"))
        .collect();
    sections.join("\n\n")
}

/// 창 한도를 크게 잡은 시험 값.
const BIG_WINDOW: u64 = 1_000_000;

/// 창 한도를 아주 작게 잡은 시험 값. 1단만으로는 못 맞추게 함.
const TINY_WINDOW: u64 = 1;

/// 시스템 메시지 하나.
fn system_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::System, body, &[])
}

/// 사용자 메시지 하나.
fn user_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::User, body, &[])
}

/// 도구 결과 메시지 하나.
fn tool_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Tool, body, &[])
}

/// 어시스턴트 메시지 하나.
fn assistant_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Assistant, body, &[])
}

/// 도구 호출 목록을 실은 어시스턴트 메시지 하나.
fn assistant_message_with_call(body: &str) -> RecordedMessage {
    let call = RecordedToolCall::new(Some("call-9".to_owned()), "bash", "{}");
    RecordedMessage::new(Role::Assistant, body, &[call])
}

/// 긴 도구 결과 하나.
fn long_tool_message() -> RecordedMessage {
    let body = format!("tool_call_id:call-1\n{}", "가".repeat(2000));
    tool_message(&body)
}

#[test]
fn fitting_context_never_calls_the_summarizer() {
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
        user_message("마지막 질문"),
    ];
    let called = std::cell::Cell::new(false);

    let result = compact_pipeline(
        &messages,
        BIG_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| {
            called.set(true);
            String::new()
        },
    );

    assert!(result.is_ok(), "stage one alone fits the window");
    assert!(
        !called.get(),
        "summarizer is not called when stage one fits"
    );
    assert!(result.unwrap().summary.is_empty(), "no summary is produced");
}

#[test]
fn empty_conversation_is_refused() {
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![system_message("규범")];

    let result = compact_pipeline(
        &messages,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    assert_eq!(
        result,
        Err(CompactFailure::NothingToDo),
        "system message alone has nothing to compact"
    );
}

#[test]
fn over_window_falls_back_to_stage_one_when_summary_still_overflows() {
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
        assistant_message("답변1"),
        user_message("미완 작업: 아직 시험이 남음"),
        user_message("다음 행동: 게이트 3종 실행"),
    ];

    let result = compact_pipeline(
        &messages,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    match result {
        Err(CompactFailure::StillOver { pruned }) => {
            assert_eq!(pruned, 1, "stage one fallback reports the pruning count");
        }
        other => panic!("expected StillOver, got {other:?}"),
    }
}

#[test]
fn invalid_summary_is_reported_as_failure() {
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
        user_message("후속 질문"),
    ];

    let result = compact_pipeline(
        &messages,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| "형식 없이 쓴 서술형".to_owned(),
    );

    assert_eq!(
        result,
        Err(CompactFailure::SummaryInvalid),
        "template mismatch rejects the run"
    );
}

#[test]
fn attempt_limit_triggers_backoff_on_the_next_call() {
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
        user_message("후속 질문"),
    ];
    for _ in 0..3 {
        let result = compact_pipeline(
            &messages,
            TINY_WINDOW,
            &mut state,
            &mut registry,
            None,
            &|_| "틀린 형식".to_owned(),
        );
        assert_eq!(result, Err(CompactFailure::SummaryInvalid));
    }

    let result = compact_pipeline(
        &messages,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    assert_eq!(
        result,
        Err(CompactFailure::Backoff),
        "over the limit waits for growth"
    );
}

#[test]
fn constraints_survive_the_compaction() {
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("푸시는 금지야"),
        long_tool_message(),
        user_message("현재 지시: 시험 통과 후 보고"),
    ];

    let result: Result<CompactOutcome, CompactFailure> = compact_pipeline(
        &messages,
        BIG_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    let outcome = result.expect("stage one fits");
    assert!(
        outcome
            .constraints
            .iter()
            .any(|text| text == "푸시는 금지야"),
        "constraint registry text is re-attached to the outcome"
    );
}

#[test]
fn original_messages_are_never_mutated() {
    let original = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
    ];
    let snapshot = original.clone();
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();

    let _ = compact_pipeline(
        &original,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    assert_eq!(
        original, snapshot,
        "the pipeline never changes the stored conversation (session jsonl keeps the original)"
    );
}

#[test]
fn default_context_window_fits_after_stage_one() {
    // 결정 20 기본 창(65536) 기준으로 1단 압축 후 창 안에 드는지 확인.
    // 창을 넘는 긴 대화를 만들어도 1단 잘라내기만으로 AC 1(전송 맥락이 창 이내)을 맞추는 경로.
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let mut messages = vec![system_message("규범"), user_message("과제")];
    // 도구 결과 30개를 붙여 기본 창을 넘는 대화로 만듦.
    for index in 0..30 {
        let body = format!("tool_call_id:call-{index}\n{}", "가".repeat(4000));
        messages.push(tool_message(&body));
        messages.push(assistant_message(&format!("답변{index}")));
    }
    let called = std::cell::Cell::new(false);

    let result = compact_pipeline(
        &messages,
        DEFAULT_CONTEXT_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| {
            called.set(true);
            good_summary()
        },
    );

    let outcome = result.expect("stage one alone fits the default window");
    assert!(
        outcome.pruned >= 1,
        "old tool outputs were pruned under the default window"
    );
    assert!(
        !called.get(),
        "summarizer is not needed once stage one fits the default window"
    );
}

#[test]
fn summary_is_redacted_before_it_is_kept() {
    // 결정 30: 압축 전송본의 요약 본문에 비밀 조각이 있으면 가린 뒤 결과에 실음.
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    // 1단만으로는 창 안쪽에 못 들게 도구 결과를 여러 개 붙여 요약을 타게 만든다.
    let mut messages = vec![system_message("규범"), user_message("과제")];
    for index in 0..5 {
        let body = format!("tool_call_id:call-{index}\n{}", "나".repeat(3000));
        messages.push(tool_message(&body));
    }
    messages.push(user_message("후속 질문"));
    // 템플릿 형식을 지키되 본문에 비밀 조각(sk- 접두)을 섞은 요약 응답.
    // 파이프라인 인자가 `&dyn Fn(&[RecordedMessage]) -> String`이라 인자 형태를 맞춘다.
    let leaky_summary = |_: &[RecordedMessage]| {
        TEMPLATE_SECTIONS
            .iter()
            .map(|section| format!("## {section}\n키: sk-abcdefghij1234567890"))
            .collect::<Vec<String>>()
            .join("\n\n")
    };

    let result: Result<CompactOutcome, CompactFailure> = compact_pipeline(
        &messages,
        BIG_WINDOW,
        &mut state,
        &mut registry,
        None,
        &leaky_summary,
    );

    let outcome = match result {
        Ok(outcome) => outcome,
        other => panic!("expected a summarized outcome, got {other:?}"),
    };
    assert!(
        !outcome.summary.contains("sk-abcdefghij1234567890"),
        "secret fragment is masked in the transmitted summary"
    );
}

#[test]
fn tool_call_identity_survives_the_pipeline() {
    // 작업 문서 "호출 신원·오류 상태·스필 참조는 보존" 확인.
    // 본문 가리기를 지나도 어시스턴트 메시지의 도구 호출 목록은 원본 그대로 남는다.
    // 요약기에 도착한 대화도 함께 모아 검증한다(클로저는 `Cell`로 상태를 넘김).
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        assistant_message_with_call("도구를 호출합니다"),
        long_tool_message(),
        user_message("후속 질문"),
    ];
    let received: std::cell::RefCell<Vec<RecordedMessage>> = std::cell::RefCell::new(Vec::new());
    let summarize = |old: &[RecordedMessage]| {
        received.borrow_mut().extend_from_slice(old);
        TEMPLATE_SECTIONS
            .iter()
            .map(|section| format!("## {section}\n내용"))
            .collect::<Vec<String>>()
            .join("\n\n")
    };

    let _ = compact_pipeline(
        &messages,
        TINY_WINDOW,
        &mut state,
        &mut registry,
        None,
        &summarize,
    );

    let seen = received.borrow();
    let with_call = seen
        .iter()
        .find(|message| message.role == Role::Assistant && !message.tool_calls.is_empty())
        .expect("assistant message with a tool call reaches the summarizer");
    assert_eq!(
        with_call.tool_calls.len(),
        1,
        "tool call list is preserved through the pipeline"
    );
    assert_eq!(
        with_call.tool_calls[0].id.as_deref(),
        Some("call-9"),
        "call id is preserved"
    );
    assert_eq!(
        with_call.tool_calls[0].name, "bash",
        "tool name is preserved"
    );
}
