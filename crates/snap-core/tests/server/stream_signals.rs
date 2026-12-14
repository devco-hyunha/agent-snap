//! 스트리밍 표시 신호 변환 시험. 업스트림 청크→델타 표시·종료·오류 신호.

use snap_core::llm::ChunkErrorKind;
use snap_core::llm::Delta;
use snap_core::llm::SseError;
use snap_core::server::stream::state::StreamState;
use snap_core::server::stream::types::Signal;
use snap_core::server::stream::types::SignalError;

/// 청크 json 하나를 SSE 줄 형태로 감음.
fn chunk(payload: serde_json::Value) -> String {
    format!("data: {}\n\n", payload)
}

#[test]
fn delta_chunk_becomes_delta_signal_with_raw_payload() {
    let mut state = StreamState::new();
    let payload = serde_json::json!({
        "choices": [{ "delta": { "content": "가" } }]
    });

    let signals = state.push(chunk(payload).as_bytes()).expect("push ok");

    assert_eq!(signals.len(), 1);
    let Signal::Delta { payload: data } = &signals[0] else {
        panic!("expected delta signal");
    };
    let parsed: serde_json::Value = serde_json::from_str(data).expect("delta payload is json");
    assert_eq!(parsed["choices"][0]["delta"]["content"], "가");
}

#[test]
fn done_marker_becomes_end_signal_with_merged_delta() {
    let mut state = StreamState::new();
    let payload = serde_json::json!({
        "choices": [{ "delta": { "content": "가" }, "finish_reason": "stop" }]
    });

    let mut signals = state.push(chunk(payload).as_bytes()).expect("push ok");
    signals.extend(state.push(b"data: [DONE]\n\n").expect("done push ok"));

    let Signal::End {
        finish_reason,
        delta,
    } = &signals[1]
    else {
        panic!("expected end signal");
    };
    assert_eq!(finish_reason.as_deref(), Some("stop"));
    assert_eq!(delta.content, "가");
}

#[test]
fn error_chunk_becomes_error_signal_and_ends_stream() {
    let mut state = StreamState::new();
    let payload = serde_json::json!({ "error": { "message": "서버 오류" } });

    let signals = state.push(chunk(payload).as_bytes()).expect("push ok");

    assert!(matches!(signals[0], Signal::Error { .. }));
    let after = state.push(b"data: {}\n\n").expect("after done is empty");
    assert!(after.is_empty(), "stream is done after error");
}

#[test]
fn finish_reason_keeps_first_value() {
    let mut state = StreamState::new();
    let first = serde_json::json!({ "choices": [{ "finish_reason": "stop" }] });
    let second = serde_json::json!({ "choices": [{ "finish_reason": "length" }] });

    state.push(chunk(first).as_bytes()).expect("first push ok");
    state
        .push(chunk(second).as_bytes())
        .expect("second push ok");
    let end = state.finish().expect("finish ok");

    let Signal::End { finish_reason, .. } = &end[0] else {
        panic!("expected end signal");
    };
    assert_eq!(finish_reason.as_deref(), Some("stop"));
}

#[test]
fn broken_json_becomes_format_error() {
    let mut state = StreamState::new();

    let got = state
        .push(b"data: {broken\n\n")
        .expect_err("broken json fails");

    let SignalError::Format(SseError::Format { index, kind }) = got else {
        panic!("expected format error");
    };
    assert_eq!(index, 1);
    assert_eq!(kind, ChunkErrorKind::Syntax);
}

#[test]
fn merged_delta_carries_full_response() {
    let mut state = StreamState::new();
    let first = serde_json::json!({ "choices": [{ "delta": { "content": "가" } }] });
    let second = serde_json::json!({
        "choices": [{ "delta": { "content": "나" }, "finish_reason": "stop" }]
    });

    state.push(chunk(first).as_bytes()).expect("first push ok");
    state
        .push(chunk(second).as_bytes())
        .expect("second push ok");
    let end = state.finish().expect("finish ok");

    let Signal::End { delta, .. } = &end[0] else {
        panic!("expected end signal");
    };
    let expected = Delta {
        content: "가나".to_owned(),
        ..Delta::default()
    };
    assert_eq!(delta.content, expected.content);
}
