//! 모르는 샘플링 항목 시험. 이름 없는 항목 거부.
use crate::material::reject_message;

#[test]
fn rejects_unknown_sampling_item() {
    let text = r#"{ "sampling": { "topk": 5 } }"#;

    let message = reject_message(text);

    assert!(
        message.contains("topk"),
        "message names the item: {message}"
    );
}
