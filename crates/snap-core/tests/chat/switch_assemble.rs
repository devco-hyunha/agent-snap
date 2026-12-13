//! 모델 교체 처리 조립 시험. 미리 압축 실행·실패 전달·상태 문서 값 옮김·문구 조립 확인.

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::SwitchHandle;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use snap_core::agent::chat::compact::types::CompactFailure;
use snap_core::agent::chat::handle_model_switch;
use snap_core::agent::chat::state_of;
use snap_core::agent::chat::switch_notices;
use snap_core::locale::model_switch::SWITCH_PRECOMPACT;
use snap_core::locale::model_switch::SWITCH_PRECOMPACT_FAILED;
use snap_core::locale::model_switch::SWITCH_STATE_SAVED;
use snap_core::locale::model_switch::SWITCH_WINDOW_FITS;

/// 1단은 넘고 요약은 맞는 중간 창 값. 잘린 뒤 대화(약 130토큰)는 넘고 요약(17토큰)은 맞는 창.
/// 1단 상한(본문 256+128자, 잘림 표시 17자)과 어림 나누기 4 기준으로 정한 값.
const MID_WINDOW: u64 = 100;

/// 기본 창 크기(결정 20).
const DEFAULT_WINDOW: u64 = 65_536;

/// 템플릿 형식의 요약 응답.
fn good_summary() -> String {
    TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용"))
        .collect::<Vec<String>>()
        .join("\n\n")
}

/// 도구 결과 하나.
fn tool_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Tool, body, &[])
}

/// 사용자 메시지 하나.
fn user_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::User, body, &[])
}

/// 어시스턴트 메시지 하나.
fn assistant_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::Assistant, body, &[])
}

/// 시스템 메시지 하나.
fn system_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::System, body, &[])
}

/// 긴 도구 결과 하나. 본문 3000자라 잘라내기 기준(1024자 초과)을 넘고 1단 뒤에도 창을 넘게 함.
fn long_tool_message() -> RecordedMessage {
    let body = format!("tool_call_id:call-1\n{}", "가".repeat(3000));
    tool_message(&body)
}

#[test]
fn smaller_over_window_triggers_pre_compaction() {
    // 더 작은 창에 대화가 넘으면 2단 압축을 미리 돌리고 결과를 실음.
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    // 도구 결과를 꼬리(최근 3메시지) 밖에 넣어 1단 잘라내기가 걸리게 함.
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
        user_message("중간 질문"),
        assistant_message("중간 답변"),
        user_message("후속 질문"),
    ];

    let handle = handle_model_switch(
        &messages,
        DEFAULT_WINDOW,
        MID_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    assert!(handle.attempted, "pre-compaction ran");
    let outcome = handle.outcome.clone().unwrap_or_else(|| {
        panic!(
            "outcome is carried, failure: {:?}, attempted: {}",
            handle.failure, handle.attempted
        )
    });
    assert!(
        !outcome.summary.is_empty(),
        "summary survived the switch compaction, pruned={}, failure={:?}",
        outcome.pruned,
        handle.failure
    );
    assert!(
        handle.failure.is_none(),
        "no failure is reported on success"
    );
}

#[test]
fn larger_window_skips_compaction() {
    // 창이 커지면 압축을 돌리지 않음.
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![system_message("규범"), long_tool_message()];

    let handle = handle_model_switch(
        &messages,
        MID_WINDOW,
        DEFAULT_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    assert!(!handle.attempted, "no compaction for a larger window");
    assert!(handle.outcome.is_none(), "no outcome is carried");
}

#[test]
fn compaction_failure_is_reported_and_switch_continues() {
    // 압축이 실패해도 교체 처리는 이어가고, 실패 이유는 결과에 실음.
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("과제"),
        long_tool_message(),
        user_message("중간 질문"),
        assistant_message("중간 답변"),
        user_message("후속 질문"),
    ];

    let handle = handle_model_switch(
        &messages,
        DEFAULT_WINDOW,
        MID_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| "형식 없는 서술형".to_owned(),
    );

    assert!(handle.attempted, "pre-compaction ran");
    assert_eq!(
        handle.failure,
        Some(CompactFailure::SummaryInvalid),
        "the failure reason is carried, outcome: {:?}",
        handle.outcome.map(|o| o.summary.len())
    );
    assert!(handle.outcome.is_none(), "no outcome on failure");
}

#[test]
fn state_of_carries_model_window_and_compaction_result() {
    // 상태 문서 값은 실제 상태만 담음(결정 72: 파일과 실제가 다르면 실제 우선).
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("푸시는 금지야"),
        long_tool_message(),
        user_message("중간 질문"),
        assistant_message("중간 답변"),
        user_message("후속 질문"),
    ];

    let handle = handle_model_switch(
        &messages,
        DEFAULT_WINDOW,
        MID_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    let snapshot = state_of("second-model", DEFAULT_WINDOW, handle.outcome.as_ref());

    assert_eq!(snapshot.model_name, "second-model");
    assert_eq!(snapshot.context_window, DEFAULT_WINDOW);
    assert!(!snapshot.summary.is_empty(), "summary is kept");
    assert!(
        snapshot
            .constraints
            .iter()
            .any(|text| text == "푸시는 금지야"),
        "constraints are kept verbatim"
    );
}

#[test]
fn notices_use_locale_keys_only() {
    // 문구는 로케일 키만 쓰고, 결과에 따라 필요한 문구만 실음.
    let succeeded = SwitchHandle {
        attempted: true,
        outcome: None,
        failure: None,
    };
    let notices = switch_notices(&succeeded, true);

    assert_eq!(
        notices,
        vec![SWITCH_PRECOMPACT.to_owned(), SWITCH_STATE_SAVED.to_owned()],
        "pre-compaction and state notices are shown"
    );

    let skipped = SwitchHandle {
        attempted: false,
        outcome: None,
        failure: None,
    };
    let notices = switch_notices(&skipped, false);

    assert_eq!(
        notices,
        vec![SWITCH_WINDOW_FITS.to_owned()],
        "only the window notice is shown when nothing ran"
    );

    let failed = SwitchHandle {
        attempted: true,
        outcome: None,
        failure: Some(CompactFailure::SummaryInvalid),
    };
    let notices = switch_notices(&failed, false);

    assert_eq!(
        notices,
        vec![SWITCH_PRECOMPACT_FAILED.to_owned()],
        "the failure notice replaces the success notice"
    );
}

#[test]
fn constraints_registry_is_shared_across_switches() {
    // 교체가 여러 번 이어져도 제약 레지스트리는 한곳에서 계속 모음(요약 파이프라인 밖 보존).
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let messages = vec![
        system_message("규범"),
        user_message("푸시는 금지야"),
        long_tool_message(),
        user_message("후속 질문"),
    ];

    let _ = handle_model_switch(
        &messages,
        DEFAULT_WINDOW,
        MID_WINDOW,
        &mut state,
        &mut registry,
        None,
        &|_| good_summary(),
    );

    assert!(
        !registry.is_empty(),
        "constraint registry keeps collecting across switches"
    );
}
