//! 설정 거부 시험. `monitor` 블록의 모르는 키·모드 밖 값·상한 범위 밖 값·전략 이름 거부.
use std::path::Path;

use snap_core::config::config_from_str;

const PATH: &str = "dir/snap.jsonc";

/// 모델 하나만 둔 최소 설정 문. `monitor` 블록을 덧붙여 씀.
fn with_monitor(monitor: &str) -> String {
    format!(
        r#"{{ "endpoints": [{{ "name": "primary", "base_url": "https://example.invalid", "kind": "ollama",
  "models": [{{ "name": "small", "id": "small-id" }}] }}], "monitor": {monitor} }}"#
    )
}

/// `monitor` 블록 안에 전략 칸을 덧붙인 설정 문.
fn with_strategy(strategy: &str) -> String {
    with_monitor(&format!(r#"{{ "strategy": {strategy} }}"#))
}

/// 거부 오류가 키 이름만 밝히고 입력 값은 감추는지 확인.
fn assert_hidden(err: &snap_core::config::ConfigError, item: &str, hidden: &str) {
    let message = err.to_string();
    assert!(
        message.contains(item),
        "message names rejected item in '{item}': {message}"
    );
    assert!(
        !message.contains(hidden),
        "message hides the input value '{hidden}': {message}"
    );
}

#[test]
fn rejects_unknown_monitor_key() {
    let err = config_from_str(&with_monitor(r#"{ "turbo": true }"#), Path::new(PATH))
        .expect_err("test expects unknown monitor key");

    assert_hidden(&err, "monitor.turbo", "true");
}

#[test]
fn rejects_bad_monitor_mode() {
    let err = config_from_str(
        &with_monitor(r#"{ "mode": "fix-everything" }"#),
        Path::new(PATH),
    )
    .expect_err("test expects bad monitor mode");

    assert_hidden(&err, "monitor.mode", "fix-everything");
}

#[test]
fn rejects_out_of_range_correction_max_attempts() {
    for value in ["0", "11", "-1"] {
        let text = format!(r#"{{ "correction_max_attempts": {value} }}"#);
        let err = config_from_str(&with_monitor(&text), Path::new(PATH))
            .expect_err("test expects out-of-range correction_max_attempts");

        assert_hidden(&err, "monitor.correction_max_attempts", value);
    }
}

#[test]
fn rejects_unknown_monitor_rule_key() {
    let err = config_from_str(
        &with_monitor(r#"{ "rules": { "mystery": true } }"#),
        Path::new(PATH),
    )
    .expect_err("test expects unknown monitor rule key");

    // 거부 이름은 `monitor.rules.<키>`까지 밝힘. 키 값은 미포함.
    let message = err.to_string();
    assert!(
        message.contains("monitor.rules.mystery"),
        "message names the rejected rule key: {message}"
    );
    assert!(
        !message.contains("true"),
        "message hides the input value: {message}"
    );
}

#[test]
fn rejects_non_object_monitor_block() {
    let err = config_from_str(&with_monitor(r#""detect-only""#), Path::new(PATH))
        .expect_err("test expects non-object monitor block rejected");

    let message = err.to_string();
    assert!(
        message.contains("monitor"),
        "message names the monitor block: {message}"
    );
    assert!(
        !message.contains("detect-only"),
        "message hides the input value: {message}"
    );
}

/// 목록 밖 전략 이름은 설정 검증에서 거부되는지 확인.
#[test]
fn rejects_unknown_monitor_strategy_name() {
    let err = config_from_str(
        &with_strategy(r#"{ "language_mix": "unknown_strategy" }"#),
        Path::new(PATH),
    )
    .expect_err("test expects unknown monitor strategy name");

    assert_hidden(&err, "monitor.strategy", "unknown_strategy");
}

/// 허용된 전략 이름 4종은 설정 검증에서 통과하는지 확인.
#[test]
fn accepts_all_monitor_strategy_names() {
    let text = with_strategy(
        r#"{ "language_mix": "sampling", "language_drift": "regenerate",
             "repetition": "continuation", "tool_repeat": "repetition_critique" }"#,
    );
    let result = config_from_str(&text, Path::new(PATH));
    assert!(result.is_ok(), "허용된 전략 이름 4종은 설정 검증 통과");
}
