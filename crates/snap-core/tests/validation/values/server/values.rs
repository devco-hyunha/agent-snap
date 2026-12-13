//! server 값 형식 시험. 주소·포트·켜기 칸별 거부와 허용 확인.

use crate::material::parse;
use crate::material::reject_message;

#[test]
fn rejects_bad_bind_address_values() {
    let cases = [
        r#"{ "server": { "bind_address": "" } }"#,
        r#"{ "server": { "bind_address": " 127.0.0.1 " } }"#,
        r#"{ "server": { "bind_address": 127 } }"#,
    ];
    for text in cases {
        let message = reject_message(text);

        assert!(
            message.contains("server.bind_address"),
            "message names bind_address in {text}: {message}"
        );
    }
}

#[test]
fn rejects_port_out_of_range() {
    let cases = [
        r#"{ "server": { "port": 0 } }"#,
        r#"{ "server": { "port": 65536 } }"#,
        r#"{ "server": { "port": -1 } }"#,
        r#"{ "server": { "port": 8080.5 } }"#,
    ];
    for text in cases {
        let message = reject_message(text);

        assert!(
            message.contains("server.port"),
            "message names port in {text}: {message}"
        );
    }
}

#[test]
fn rejects_non_boolean_allow_external() {
    let text = r#"{ "server": { "allow_external": "yes" } }"#;

    let message = reject_message(text);

    assert!(
        message.contains("server.allow_external"),
        "message names allow_external: {message}"
    );
}

#[test]
fn accepts_valid_server_values() {
    let text =
        r#"{ "server": { "bind_address": "127.0.0.1", "port": 8080, "allow_external": true } }"#;

    let config = parse(text).expect("test accepts valid server values");

    assert_eq!(config.server.bind_address, "127.0.0.1");
    assert_eq!(config.server.port, 8080);
    assert!(config.server.allow_external);
}
