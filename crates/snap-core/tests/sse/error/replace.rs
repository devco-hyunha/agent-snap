//! 가림 치환 단정. 구분자 안 값만 가렸음 표시로 바뀌는지, Debug·폴백에서 값이 안 나오는지 확인.
//! 가림 대상 판별 단정은 `hidden.rs`가 담당.

use snap_core::llm::redact_summary;

const SECRET_MARK: &str = "sk-secretvalue123";

#[test]
fn summary_debug_hides_value() {
    let summary = redact_summary(&format!("key={SECRET_MARK}"));

    let shown = format!("{summary:?}");
    assert!(
        !shown.contains(SECRET_MARK),
        "debug must not carry the value: {shown}"
    );
}

#[test]
fn key_inside_delimiter_token_is_replaced_in_summary() {
    let forms = [
        format!("Bearer:{SECRET_MARK}"),
        format!("Bearer={SECRET_MARK}"),
        format!("({SECRET_MARK})"),
        format!(r#""detail":"{SECRET_MARK}""#),
    ];

    for form in forms {
        let summary = redact_summary(&format!("quota {form} exceeded"));
        let shown = summary.expose();
        assert!(
            !shown.contains(SECRET_MARK),
            "key inside delimiters must be hidden: {shown}"
        );
        assert!(
            shown.contains("quota") && shown.contains("exceeded"),
            "plain words stay: {shown}"
        );
    }
}

#[test]
fn error_without_message_fallback_hides_key() {
    let payload = format!(r#"{{"error": {{"detail": "{SECRET_MARK}"}}}}"#);
    #[allow(clippy::unwrap_used)]
    let shown = super::stream_error_from(&payload).to_string();

    assert!(
        !shown.contains(SECRET_MARK),
        "fallback must not carry the key: {shown}"
    );
}
