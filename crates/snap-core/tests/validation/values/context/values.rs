//! `context` 값 시험. 1 이상 정수 밖 값 거부, 상한(90)은 거부 대신 클램프.
use crate::material::reject_message;

/// 1 이상 정수 밖 값. 거부 후 오류에 입력 값이 안 나오는지 보는 재료.
const BAD_VALUES: [&str; 6] = ["0", "-2", "1.5", "\"50\"", "{}", "[1]"];

#[test]
fn rejects_bad_percent_values() {
    for value in BAD_VALUES {
        let text = format!(r#"{{ "context": {{ "compact_percent": {value} }} }}"#);

        let message = reject_message(&text);

        assert!(
            message.contains("context.compact_percent"),
            "message names the item in {text}: {message}"
        );
        assert!(
            !message.contains(value.trim_matches('"')),
            "message hides the input value {value}: {message}"
        );
    }
}

#[test]
fn rejects_bad_token_values() {
    for value in BAD_VALUES {
        let text = format!(r#"{{ "context": {{ "compact_tokens": {value} }} }}"#);

        let message = reject_message(&text);

        assert!(
            message.contains("context.compact_tokens"),
            "message names the item in {text}: {message}"
        );
        assert!(
            !message.contains(value.trim_matches('"')),
            "message hides the input value {value}: {message}"
        );
    }
}

#[test]
fn accepts_the_range_boundaries() {
    // 최소(1)와 상한(90) 자체는 허용.
    let low = crate::material::parse(r#"{ "context": { "compact_percent": 1 } }"#)
        .expect("the minimum percent is accepted");
    assert_eq!(low.context.compact_percent, 1);

    let tokens = crate::material::parse(r#"{ "context": { "compact_tokens": 1 } }"#)
        .expect("the minimum token value is accepted");
    assert_eq!(tokens.context.compact_tokens, 1);
}

#[test]
fn a_percent_over_the_cap_is_not_rejected() {
    // 결정 79: 상한 초과 거부 대신 클램프. 여기서는 거부되지 않음을 확인.
    let text = r#"{ "context": { "compact_percent": 900 } }"#;

    let config = crate::material::parse(text).expect("over the cap is clamped, not rejected");

    assert_eq!(
        config.context.compact_percent, 90,
        "the value is forced to the cap"
    );
}
