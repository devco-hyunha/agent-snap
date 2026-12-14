//! 서버 설정 기본값 시험. `server` 칸 생략 시 기본 루프백·포트·꺼짐 확인.
use std::path::Path;

use snap_core::config::config_from_str;
use snap_core::consts::server::DEFAULT_SERVER_ALLOW_EXTERNAL;
use snap_core::consts::server::DEFAULT_SERVER_BIND_ADDRESS;
use snap_core::consts::server::DEFAULT_SERVER_PORT;

const PATH: &str = "dir/snap.jsonc";

#[test]
fn omitted_server_defaults_to_loopback() {
    let text = "{}";

    let config = config_from_str(text, Path::new(PATH)).expect("test reads empty config");

    assert_eq!(config.server.bind_address, DEFAULT_SERVER_BIND_ADDRESS);
    assert_eq!(config.server.port, DEFAULT_SERVER_PORT);
    assert_eq!(
        config.server.allow_external, DEFAULT_SERVER_ALLOW_EXTERNAL,
        "external binding stays off by default"
    );
}

#[test]
fn defaults_name_loopback_address() {
    assert_eq!(
        DEFAULT_SERVER_BIND_ADDRESS, "127.0.0.1",
        "default bind address is the local loopback"
    );
}
