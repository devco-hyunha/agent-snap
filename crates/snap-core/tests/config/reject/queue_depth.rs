//! 설정 거부 에이전트 큐 깊이 시험. 큐 깊이 키 인정과 0·음수 거부 확인.
use std::path::Path;

use snap_core::config::config_from_str;

const PATH: &str = "dir/snap.jsonc";

/// 큐 깊이 키를 넣으면 값이 그대로 읽힘(검증 목록에 등록돼야 성립).
#[test]
fn reads_queue_depth_from_agent_block() {
    let text = r#"{ "agent": { "queue_depth": 3 } }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads queue depth");

    assert_eq!(config.agent.queue_depth, 3, "설정한 깊이 그대로");
}

/// 큐 깊이가 0이면 거부. 무한 대기를 금지하는 검사.
#[test]
fn rejects_zero_queue_depth() {
    let text = r#"{ "agent": { "queue_depth": 0 } }"#;

    let err = config_from_str(text, Path::new(PATH)).expect_err("test expects zero depth");
    let message = err.to_string();

    assert!(
        message.contains("queue_depth"),
        "message names the rejected key"
    );
}

/// 큐 깊이가 음수면 거부.
#[test]
fn rejects_negative_queue_depth() {
    let text = r#"{ "agent": { "queue_depth": -1 } }"#;

    let err = config_from_str(text, Path::new(PATH)).expect_err("test expects negative depth");
    let message = err.to_string();

    assert!(
        message.contains("queue_depth"),
        "message names the rejected key"
    );
}

/// 큐 깊이가 1이면 통과(최소 경계).
#[test]
fn reads_minimum_queue_depth() {
    let text = r#"{ "agent": { "queue_depth": 1 } }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads minimum depth");

    assert_eq!(config.agent.queue_depth, 1, "최소값은 허용");
}
