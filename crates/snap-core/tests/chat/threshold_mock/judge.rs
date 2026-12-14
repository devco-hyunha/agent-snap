//! 임계치 판정 요구: 설정 값이 판정에 그대로 실리고, 임계 위치에서 미리 압축 대상이 되는지.
//! 실행 경유 압축은 `via_run` 파일이 맡음.

use snap_core::agent::chat::compact_due;
use snap_core::agent::chat::effective_limit_of;
use snap_core::agent::chat::threshold_of;
use snap_core::config::config_from_str;
use std::path::Path;

use super::materials::{config, conversation};

#[allow(clippy::expect_used)]
#[test]
fn compaction_starts_at_the_threshold_not_at_the_window() {
    // 결정 79 확인: 창(1000)의 절반(500토큰)에서 이미 압축 대상.
    let config = config();
    let messages = conversation(520 * 4);

    let verdict = compact_due(&messages, &config);

    assert!(
        verdict.needed,
        "the threshold triggers before the window fills up"
    );
    assert_eq!(
        verdict.effective_limit, 500,
        "the limit is half of the window"
    );
    assert!(
        verdict.tokens < 1000,
        "the conversation has not reached the window yet"
    );
}

#[test]
fn nothing_triggers_below_the_threshold() {
    // 임계 아래에서는 미리 압축 대상이 아님.
    let config = config();
    let messages = conversation(100 * 4);

    let verdict = compact_due(&messages, &config);

    assert!(
        !verdict.needed,
        "below the threshold there is no compaction"
    );
}

#[test]
fn the_threshold_comes_from_the_configured_values() {
    // 설정 값이 판정에 그대로 실림(임의 수치 아님).
    let config = config();

    let threshold = threshold_of(&config);

    assert_eq!(threshold.percent, 50, "the configured percent is used");
    assert_eq!(
        threshold.tokens, 1_000_000,
        "the configured tokens are used"
    );
}

#[test]
fn the_clamped_percent_reaches_the_compaction_decision() {
    // 90 초과 퍼센트는 90으로 클램프된 뒤 판정에 실림.
    let text = r#"{
  "endpoints": [
    { "name": "local", "base_url": "http://127.0.0.1:1/v1", "kind": "openai",
      "models": [
        { "name": "test-model", "id": "test-id", "context_window": 1000 }
      ] }
  ],
  "context": { "compact_percent": 95, "compact_tokens": 1000000 }
}"#;
    let config = config_from_str(text, Path::new("test-snap.jsonc")).expect("config parses");

    let threshold = threshold_of(&config);

    assert_eq!(threshold.percent, 90, "the percent was clamped to the cap");
    assert_eq!(
        effective_limit_of(1000, &threshold),
        900,
        "the clamped limit is ninety percent of the window"
    );
}
