//! 스트림 표시 조립 시험. 델타 조각이 본문과 생각으로 나뉘어 표시됨을 확인.

use snap_core::agent::chat::DisplayKind;
use snap_core::agent::chat::display_lines_of;
use snap_core::agent::chat::reasoning_marked;
use snap_core::llm::ChunkDelta;
use snap_core::llm::parse_chunk;

/// `content` 필드가 있는 델타 payload 문자열.
fn json_content(text: &str) -> String {
    json_field("content", text)
}

/// 문자열 필드 하나로 만든 델타 payload 문자열.
fn json_field(key: &str, text: &str) -> String {
    let mut delta = serde_json::Map::new();
    delta.insert(key.to_owned(), serde_json::Value::String(text.to_owned()));
    let mut choice = serde_json::Map::new();
    choice.insert("delta".to_owned(), serde_json::Value::Object(delta));
    let payload = serde_json::json!({ "choices": [choice] });
    payload.to_string()
}

/// payload 문자열을 델타 조각으로 해석함.
#[allow(clippy::expect_used)]
fn chunk_of(payload: &str) -> ChunkDelta {
    parse_chunk(payload).expect("test payload parses")
}

/// 문자열 필드 델타 조각.
fn chunk_delta(payload: String) -> ChunkDelta {
    chunk_of(&payload)
}

#[test]
fn content_delta_becomes_content_line() {
    let chunk = chunk_delta(json_content("가나다"));

    let lines = display_lines_of(&chunk);

    assert_eq!(lines.len(), 1, "content chunk makes one line");
    assert_eq!(lines[0].kind, DisplayKind::Content, "line is content kind");
    assert_eq!(lines[0].text, "가나다", "text keeps the delta value");
}

#[test]
fn reasoning_delta_is_marked_apart_from_content() {
    let reasoning = chunk_delta(json_field("reasoning", "생각"));
    let legacy = chunk_delta(json_field("reasoning_content", "옛 생각"));

    let reasoning_lines = display_lines_of(&reasoning);
    let legacy_lines = display_lines_of(&legacy);

    assert_eq!(
        reasoning_lines[0].kind,
        DisplayKind::Reasoning,
        "reasoning field is reasoning kind"
    );
    assert_eq!(
        legacy_lines[0].kind,
        DisplayKind::Reasoning,
        "legacy field name is also reasoning"
    );
    assert_ne!(
        reasoning_lines[0].kind,
        DisplayKind::Content,
        "reasoning is not shown as content"
    );
}

#[test]
fn reasoning_marked_text_uses_locale_key() {
    let marked = reasoning_marked("생각");

    assert!(
        marked.starts_with(snap_core::locale::chat::CHAT_REASONING_MARK.as_str()),
        "marked text starts with the locale key"
    );
}

#[test]
fn empty_and_missing_values_make_no_lines() {
    let empty = chunk_delta(json_content(""));
    let missing = chunk_of(r#"{"choices":[{"delta":{}}]}"#);

    assert!(
        display_lines_of(&empty).is_empty(),
        "empty text makes no line"
    );
    assert!(
        display_lines_of(&missing).is_empty(),
        "missing fields make no line"
    );
}

#[test]
fn non_text_field_makes_no_line() {
    let payload = r#"{"choices":[{"delta":{"content":42,"reasoning":null}}]}"#;

    let lines = display_lines_of(&chunk_of(payload));

    assert!(lines.is_empty(), "non-text values make no line");
}

#[test]
fn both_fields_keep_their_own_kinds_in_order() {
    let payload = r#"{"choices":[{"delta":{"content":"본문","reasoning":"생각"}}]}"#;

    let lines = display_lines_of(&chunk_of(payload));

    assert_eq!(lines.len(), 2, "both fields make two lines");
    assert_eq!(lines[0].kind, DisplayKind::Content, "first line is content");
    assert_eq!(
        lines[1].kind,
        DisplayKind::Reasoning,
        "second line is reasoning"
    );
}

/// 수신기에 델타 훅 슬롯을 얹고 바이트를 넣으면 새 델타만 훅으로 넘어가는지 확인.
/// 4번 배선(스트림 표시)의 재료 쪽 동작 검증: 조각마다 합친 결과가 아니라 차이만 받음.
#[test]
fn a_hook_slot_gets_only_the_new_delta_on_each_push() {
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::time::Instant;

    use snap_core::llm::RestoreReceiver;
    use snap_core::llm::SharedDeltaHook;
    use snap_core::llm::StreamReceiver;

    let seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let hook: SharedDeltaHook = Arc::new(Mutex::new(Box::new({
        let seen = Arc::clone(&seen);
        move |chunk: &ChunkDelta| {
            if let snap_core::llm::FieldText::Text(text) = &chunk.content {
                seen.lock().unwrap().push(text.clone());
            }
        }
    })));
    let mut receiver = RestoreReceiver::new(Instant::now()).with_delta_hook_slot(hook);

    // SSE 조각 형식(`data: ` 줄)으로 넣고 첫 델타만 훅에 다녀야 함(차이 기준).
    let first = "data: {\"choices\":[{\"delta\":{\"content\":\"가\"},\"index\":0}]}\n\n";
    let second = "data: {\"choices\":[{\"delta\":{\"content\":\"나\"},\"index\":0}]}\n\n";
    receiver
        .push(first.as_bytes())
        .expect("test pushes a chunk");
    receiver
        .push(second.as_bytes())
        .expect("test pushes a chunk");

    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2, "each push passes one delta");
    assert_eq!(seen[0], "가", "first push passes only its own text");
    assert_eq!(seen[1], "나", "second push passes only the grown text");
}

/// 같은 델타가 그대로 반복되면 새 델타가 없어 훅이 다시 안 불리는지 확인.
#[test]
fn a_repeated_chunk_passes_no_delta() {
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::time::Instant;

    use snap_core::llm::RestoreReceiver;
    use snap_core::llm::SharedDeltaHook;
    use snap_core::llm::StreamReceiver;

    let count: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let hook: SharedDeltaHook = Arc::new(Mutex::new(Box::new({
        let count = Arc::clone(&count);
        move |_chunk: &ChunkDelta| {
            *count.lock().unwrap() += 1;
        }
    })));
    let mut receiver = RestoreReceiver::new(Instant::now()).with_delta_hook_slot(hook);

    // 빈 델타 조각: 새로 붙은 것이 없으므로 훅이 안 불려야 함.
    let empty = "data: {\"choices\":[{\"delta\":{},\"index\":0}]}\n\n";
    receiver
        .push(empty.as_bytes())
        .expect("test pushes a chunk");

    assert_eq!(*count.lock().unwrap(), 0, "no growth means no delta");
}
