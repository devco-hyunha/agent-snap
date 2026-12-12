//! `agent.script_timeout_seconds` 설정 시험. 기본값·읽기·0·음수·문자열 거부.

use std::path::Path;

use snap_core::config::config_from_str;
use snap_core::consts::agent::DEFAULT_SCRIPT_TIMEOUT_SECONDS;

const PATH: &str = "dir/snap-execute-config.jsonc";

#[test]
fn script_timeout_default_is_30() {
    let config = config_from_str("{}", Path::new(PATH)).expect("test config parses");

    assert_eq!(
        config.agent.script_timeout_seconds, DEFAULT_SCRIPT_TIMEOUT_SECONDS,
        "script timeout default is 30 seconds"
    );
}

#[test]
fn script_timeout_reads_config_value() {
    let text = r#"{ "agent": { "script_timeout_seconds": 5 } }"#;
    let config = config_from_str(text, Path::new(PATH)).expect("test reads script timeout");

    assert_eq!(
        config.agent.script_timeout_seconds, 5,
        "script timeout reads the config value"
    );
}

#[test]
fn script_timeout_rejects_zero() {
    let text = r#"{ "agent": { "script_timeout_seconds": 0 } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "zero script timeout is rejected");
}

#[test]
fn script_timeout_rejects_negative() {
    let text = r#"{ "agent": { "script_timeout_seconds": -1 } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "negative script timeout is rejected");
}

#[test]
fn script_timeout_rejects_text_value() {
    let text = r#"{ "agent": { "script_timeout_seconds": "무한대" } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "text script timeout is rejected");
}
