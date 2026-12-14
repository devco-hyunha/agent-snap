//! `context` 키 시험. 모르는 키는 `context.<항목>` 이름으로 거부.
use crate::material::reject_message;

#[test]
fn rejects_unknown_context_key() {
    let text = r#"{ "context": { "compact_ratio": 50 } }"#;

    let message = reject_message(text);

    assert!(
        message.contains("context.compact_ratio"),
        "message names the context item: {message}"
    );
    assert!(
        !message.contains("50"),
        "message hides the input value: {message}"
    );
}

#[test]
fn rejects_a_non_object_context() {
    // 블록 자체가 객체가 아니면 블록 이름으로 거부.
    let text = r#"{ "context": 50 }"#;

    let message = reject_message(text);

    assert!(
        message.contains("context"),
        "message names the block: {message}"
    );
    assert!(
        !message.contains("50"),
        "message hides the value: {message}"
    );
}

#[test]
fn accepts_both_known_keys_together() {
    // 허용 키 2종은 함께 쓸 수 있음.
    let text = r#"{ "context": { "compact_percent": 70, "compact_tokens": 3000 } }"#;

    let config = crate::material::parse(text).expect("both known keys are accepted");

    assert_eq!(config.context.compact_percent, 70);
    assert_eq!(config.context.compact_tokens, 3000);
}
