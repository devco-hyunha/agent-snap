//! `agent` 설정 시험. `agent` 섹션 기본값(600초·300초·30초)과 설정 읽기 확인.

use std::path::Path;

use snap_core::config::AgentSettings;
use snap_core::config::config_from_str;
use snap_core::consts::agent::DEFAULT_APPROVAL_SECONDS;
use snap_core::consts::agent::DEFAULT_RUN_COMMAND_SECONDS;
use snap_core::consts::agent::DEFAULT_WAKE_INTERVAL_SECONDS;

const PATH: &str = "dir/snap.jsonc";

#[test]
fn agent_section_defaults_are_600_and_300() {
    let config = config_from_str("{}", Path::new(PATH)).expect("test config parses");

    assert_eq!(
        config.agent.run_command_deadline, DEFAULT_RUN_COMMAND_SECONDS,
        "run_command deadline default is 600 seconds"
    );
    assert_eq!(
        config.agent.approval_deadline, DEFAULT_APPROVAL_SECONDS,
        "approval deadline default is 300 seconds"
    );
    assert_eq!(DEFAULT_RUN_COMMAND_SECONDS, 600, "run default is 600");
    assert_eq!(DEFAULT_APPROVAL_SECONDS, 300, "approval default is 300");
}

#[test]
fn agent_wake_interval_default_is_30() {
    let config = config_from_str("{}", Path::new(PATH)).expect("test config parses");

    assert_eq!(
        config.agent.wake_interval_seconds, DEFAULT_WAKE_INTERVAL_SECONDS,
        "wake interval default is 30 seconds"
    );
    assert_eq!(DEFAULT_WAKE_INTERVAL_SECONDS, 30, "wake default is 30");
}

#[test]
fn agent_settings_default_matches_constants() {
    let settings = AgentSettings::default();

    assert_eq!(
        settings.run_command_deadline, DEFAULT_RUN_COMMAND_SECONDS,
        "default struct reads the run constant"
    );
    assert_eq!(
        settings.approval_deadline, DEFAULT_APPROVAL_SECONDS,
        "default struct reads the approval constant"
    );
    assert_eq!(
        settings.wake_interval_seconds, DEFAULT_WAKE_INTERVAL_SECONDS,
        "default struct reads the wake constant"
    );
}

#[test]
fn reads_agent_section_values() {
    let text = r#"{ "agent": { "run_command_deadline": 45, "approval_deadline": 7, "wake_interval_seconds": 5 } }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads agent section");

    assert_eq!(
        config.agent.run_command_deadline, 45,
        "run_command deadline reads the config value"
    );
    assert_eq!(
        config.agent.approval_deadline, 7,
        "approval deadline reads the config value"
    );
    assert_eq!(
        config.agent.wake_interval_seconds, 5,
        "wake interval reads the config value"
    );
}

#[test]
fn rejects_unknown_agent_key() {
    let text = r#"{ "agent": { "unknown_key": 10 } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "unknown agent key is rejected");
}

#[test]
fn rejects_zero_agent_seconds() {
    let text = r#"{ "agent": { "approval_deadline": 0 } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "zero seconds is rejected");
}

#[test]
fn rejects_zero_wake_interval() {
    let text = r#"{ "agent": { "wake_interval_seconds": 0 } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "zero wake interval is rejected");
}

#[test]
fn rejects_negative_wake_interval() {
    let text = r#"{ "agent": { "wake_interval_seconds": -1 } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "negative wake interval is rejected");
}

#[test]
fn rejects_infinite_wake_interval() {
    let text = r#"{ "agent": { "wake_interval_seconds": "무한대" } }"#;

    let result = config_from_str(text, Path::new(PATH));

    assert!(result.is_err(), "non-integer wake interval is rejected");
}
