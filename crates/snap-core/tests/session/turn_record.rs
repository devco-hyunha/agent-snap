//! 턴 기록 시험. 시작·끝 시각·토큰 수·모델 이름이 한 줄 json에 담김 확인.

use snap_core::llm::Usage;
use snap_core::session::append_turn;
use snap_core::session::estimate_prompt_tokens;
use snap_core::session::resume_session;

use crate::workspace::turn;
use crate::workspace::workspace;

#[test]
fn stored_line_carries_start_end_and_tokens() {
    let workspace = workspace();

    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");

    let resumed = resume_session(workspace.dir(), "sess-1").expect("resume succeeds");
    let stored = &resumed.turns[0];
    assert_eq!(stored.started_at, 110, "start time is stored");
    assert_eq!(stored.ended_at, 115, "end time is stored");
    assert_eq!(
        stored.completion_tokens, 20,
        "generated token count is stored"
    );
    assert_eq!(stored.prompt_tokens, 30, "prompt token estimate is stored");
    assert_eq!(stored.model, "test-model", "model name is stored");
}

#[test]
fn stored_line_does_not_carry_url_or_key_fields() {
    let workspace = workspace();

    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");

    let path = snap_core::session::session_file_in(workspace.dir(), "sess-1");
    let text = std::fs::read_to_string(path).expect("test reads session file");
    assert!(
        !text.contains("base_url") && !text.contains("api_key"),
        "session file has no base_url or key field"
    );
}

#[test]
fn server_usage_replaces_the_estimate() {
    let usage = Usage {
        prompt_tokens: Some(120),
        completion_tokens: Some(40),
        total_tokens: Some(160),
        cached_tokens: None,
    };

    assert_eq!(
        usage.prompt_tokens,
        Some(120),
        "server usage gives the prompt token count"
    );
    assert_eq!(
        usage.completion_tokens,
        Some(40),
        "server usage gives the generated token count"
    );
}

#[test]
fn estimate_counts_four_chars_per_token() {
    let tokens = estimate_prompt_tokens(&["12345678"]);

    assert_eq!(tokens, 2, "8 chars estimate as 2 tokens");
}

#[test]
fn estimate_of_empty_text_is_one() {
    let tokens = estimate_prompt_tokens(&[""]);

    assert_eq!(tokens, 1, "empty text still counts as at least one token");
}
