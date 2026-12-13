//! 서버 설정 읽기 시험. `server` 칸 값 읽기와 부분 생략 확인.
use std::path::Path;

use snap_core::config::config_from_str;

const PATH: &str = "dir/snap.jsonc";

#[test]
fn reads_server_values() {
    let text =
        r#"{ "server": { "bind_address": "0.0.0.0", "port": 9000, "allow_external": true } }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads server block");

    assert_eq!(config.server.bind_address, "0.0.0.0");
    assert_eq!(config.server.port, 9000);
    assert!(config.server.allow_external);
}

#[test]
fn partial_server_block_fills_other_defaults() {
    let text = r#"{ "server": { "port": 9001 } }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads partial server block");

    assert_eq!(config.server.bind_address, "127.0.0.1");
    assert_eq!(config.server.port, 9001);
    assert!(!config.server.allow_external);
}
