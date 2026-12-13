//! 모델 교체 창 재계산 판정 시험. 새 모델 `context_window`로 압축 필요 여부 확인(결정 20).

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::precompact_needed;
use snap_core::agent::chat::verdict_for;

/// 창 한도를 크게 잡은 시험 값.
const BIG_WINDOW: u64 = 1_000_000;

/// 창 한도를 아주 작게 잡은 시험 값.
const TINY_WINDOW: u64 = 1;

/// 기본 창 크기(결정 20).
const DEFAULT_WINDOW: u64 = 65_536;

/// 긴 도구 결과 하나.
fn long_tool_message() -> RecordedMessage {
    let body = format!("tool_call_id:call-1\n{}", "가".repeat(4000));
    RecordedMessage::new(Role::Tool, &body, &[])
}

/// 사용자 메시지 하나.
fn user_message(body: &str) -> RecordedMessage {
    RecordedMessage::new(Role::User, body, &[])
}

#[test]
fn smaller_window_with_oversized_conversation_needs_precompact() {
    // 더 작은 창으로 바꾸고 대화가 새 창을 넘으면 미리 압축이 필요.
    let messages = vec![user_message("과제"), long_tool_message()];

    let verdict = verdict_for(&messages, DEFAULT_WINDOW, TINY_WINDOW);

    assert!(verdict.shrunk, "new window is smaller");
    assert!(
        verdict.over_new_window,
        "conversation exceeds the tiny window"
    );
    assert!(
        precompact_needed(&verdict),
        "smaller window over the limit needs pre-compaction"
    );
}

#[test]
fn larger_window_never_needs_precompact() {
    // 같은 대화라도 창이 커지면 압축이 필요 없음.
    let messages = vec![user_message("과제"), long_tool_message()];

    let verdict = verdict_for(&messages, TINY_WINDOW, DEFAULT_WINDOW);

    assert!(!verdict.shrunk, "new window is larger");
    assert!(
        !precompact_needed(&verdict),
        "a larger window never triggers pre-compaction"
    );
}

#[test]
fn same_window_never_needs_precompact() {
    // 창이 같으면 변화가 없어 미리 압축하지 않음.
    let messages = vec![user_message("과제"), long_tool_message()];

    let verdict = verdict_for(&messages, TINY_WINDOW, TINY_WINDOW);

    assert!(!verdict.shrunk, "same window is not a shrink");
    assert!(verdict.over_new_window, "conversation still over the limit");
    assert!(
        !precompact_needed(&verdict),
        "same window does not trigger pre-compaction"
    );
}

#[test]
fn smaller_window_with_fitting_conversation_skips_precompact() {
    // 더 작은 창이어도 대화가 창 안에 들면 미리 압축하지 않음.
    let messages = vec![user_message("짧은 질문")];

    let verdict = verdict_for(&messages, DEFAULT_WINDOW, BIG_WINDOW);

    assert!(!verdict.shrunk, "new window is larger here");
    assert!(!verdict.over_new_window, "conversation fits the window");
    assert!(!precompact_needed(&verdict), "fits means no pre-compaction");
}
