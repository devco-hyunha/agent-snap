//! server 키 시험. 모르는 키 거부와 값 미포함 확인.

use crate::material::reject_message;

#[test]
fn rejects_unknown_server_key() {
    let text = r#"{ "server": { "host": "1.2.3.4" } }"#;

    let message = reject_message(text);

    assert!(
        message.contains("server.host"),
        "message names server item: {message}"
    );
    assert!(
        !message.contains("1.2.3.4"),
        "message hides input value: {message}"
    );
}

#[test]
fn rejects_non_object_server_block() {
    let text = r#"{ "server": 5 }"#;

    let message = reject_message(text);

    assert!(
        message.contains("server"),
        "message names the server block: {message}"
    );
}
