//! 선택 도구 그룹 등록(`build_session_registry`) 단위 시험.

use std::path::Path;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::run::build_registry;
use snap_core::run::build_session_registry;

#[allow(clippy::expect_used)]
fn config_with_agent(extra: &str) -> Config {
    let text = format!(r#"{{ "agent": {{ {extra} }} }}"#);
    config_from_str(&text, Path::new("test.jsonc")).expect("config parses")
}

#[test]
fn base_registry_keeps_seven_tools() {
    let reg = build_registry();
    assert_eq!(reg.len(), 7, "base registry stays 7 tools");
}

#[test]
#[allow(clippy::expect_used)]
fn session_registry_adds_ask_user_and_checkpoint_by_default() {
    let temp = tempfile::tempdir().expect("temp dir");
    let config = config_with_agent("");
    let reg = build_session_registry(&config, temp.path(), temp.path());
    assert_eq!(
        reg.len(),
        15,
        "7 base + delete/move + ask_user + checkpoint + ctx(2) + memory(2)"
    );
    assert!(reg.find("delete_file").is_some());
    assert!(reg.find("move_file").is_some());
    assert!(reg.find("ask_user").is_some());
    assert!(reg.find("checkpoint").is_some());
    assert!(reg.find("ctx_search").is_some());
    assert!(reg.find("ctx_resume").is_some());
    assert!(reg.find("memory_write").is_some());
    assert!(reg.find("memory_delete").is_some());
    assert!(reg.find("web_fetch").is_none());
    assert!(reg.find("file_symbols").is_none());
    assert!(reg.find("execute").is_none());
}

#[test]
#[allow(clippy::expect_used)]
fn session_registry_enables_optional_tool_groups() {
    let temp = tempfile::tempdir().expect("temp dir");
    let config = config_with_agent(
        r#""enable_web_tools": true, "enable_symbol_tools": true, "enable_execute_tool": true"#,
    );
    let reg = build_session_registry(&config, temp.path(), temp.path());
    assert!(reg.find("web_fetch").is_some());
    assert!(reg.find("web_search").is_some());
    assert!(reg.find("web_write").is_some());
    assert!(reg.find("file_diagnostics").is_some());
    assert!(reg.find("file_symbols").is_some());
    assert!(reg.find("find_declaration").is_some());
    assert!(reg.find("find_refs").is_some());
    assert!(reg.find("find_symbol").is_some());
    assert!(reg.find("rename_symbol").is_some());
    assert!(reg.find("replace_symbol").is_some());
    assert!(reg.find("execute").is_some());
    assert_eq!(reg.len(), 26, "15 + web 3 + symbol 7 + execute 1");
}

#[test]
#[allow(clippy::expect_used)]
fn session_registry_skips_unreachable_mcp_server_safely() {
    let temp = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        temp.path().join("mcp.jsonc"),
        r#"{ "servers": [{ "name": "broken", "command": "no-such-mcp-binary-snap" }] }"#,
    )
    .expect("write mcp.jsonc");
    let config = config_with_agent("");
    let reg = build_session_registry(&config, temp.path(), temp.path());
    assert_eq!(reg.len(), 15, "broken MCP does not abort session");
}
