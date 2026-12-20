//! 설정 기본값 시험. `monitor` 생략 시 기본값(켜짐·감지만·상한 3·규칙 참).
use std::path::Path;

use snap_core::config::config_from_str;
use snap_core::consts::monitor::CORRECTION_MAX_ATTEMPTS;
use snap_core::consts::monitor::MONITOR_ENABLED_DEFAULT;
use snap_core::monitor::CorrectionMode;

const PATH: &str = "dir/snap.jsonc";

/// 모델 하나만 둔 최소 설정 문. `monitor` 칸을 덧붙여 씀.
const BASE: &str = r#"{ "endpoints": [{ "name": "primary", "base_url": "https://example.invalid", "kind": "ollama",
  "models": [{ "name": "small", "id": "small-id" }] }]"#;

#[test]
fn omitted_monitor_uses_defaults() {
    let text = format!("{BASE}}}");

    let config =
        config_from_str(&text, Path::new(PATH)).expect("test reads config without monitor");

    assert!(
        config.monitor.enabled,
        "omitted monitor enabled defaults to true"
    );
    assert_eq!(
        config.monitor.mode,
        CorrectionMode::DetectOnly,
        "omitted monitor mode defaults to detect-only"
    );
    assert_eq!(
        config.monitor.correction_max_attempts, CORRECTION_MAX_ATTEMPTS,
        "omitted correction_max_attempts defaults to 3"
    );
    assert!(
        config.monitor.rules.language_mix
            && config.monitor.rules.language_drift
            && config.monitor.rules.repetition
            && config.monitor.rules.tool_repeat,
        "omitted rules all default to on"
    );
    const { assert!(MONITOR_ENABLED_DEFAULT, "default constant names monitor on") };
}

#[test]
fn partial_monitor_blocks_keep_other_defaults() {
    let text = format!(r#"{BASE}, "monitor": {{ "mode": "detect-and-correct" }} }}"#);

    let config =
        config_from_str(&text, Path::new(PATH)).expect("test reads config with partial monitor");

    assert_eq!(
        config.monitor.mode,
        CorrectionMode::DetectAndCorrect,
        "given mode is read"
    );
    assert!(config.monitor.enabled, "other keys fall back to defaults");
    assert_eq!(
        config.monitor.correction_max_attempts, CORRECTION_MAX_ATTEMPTS,
        "other keys fall back to defaults"
    );
}
