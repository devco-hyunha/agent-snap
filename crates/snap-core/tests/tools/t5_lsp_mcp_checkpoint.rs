//! LSP 세션 풀·MCP `args`/`env`/`headers`·`export`·체크포인트 격리 시험.

use std::collections::BTreeMap;

use snap_core::tools::mcp::McpServerDecl;
use snap_core::tools::mcp::decl_parse::parse_decls;
use snap_core::tools::mcp::export_shareable_decls;
use snap_core::tools::mcp::load_merged_decls;

#[test]
fn mcp_parse_and_export_strip_secrets_and_merge_project_decls() {
    let cfg = tempfile::tempdir().expect("cfg");
    let proj = tempfile::tempdir().expect("proj");

    let raw = r#"[
        {
            "name": "docs",
            "transport": "stdio",
            "command": "npx",
            "args": ["-y", "@org/mcp-docs"],
            "env": { "MODE": "prod", "API_TOKEN": "sk-secret1234567890" },
            "headers": { "Authorization": "Bearer secret" },
            "approval_mode": "ask_writes",
            "shareable": true
        },
        {
            "name": "private_srv",
            "transport": "remote",
            "url": "https://example.invalid/mcp",
            "shareable": false
        }
    ]"#;
    let parsed = parse_decls(raw);
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].args, vec!["-y", "@org/mcp-docs"]);
    assert_eq!(parsed[0].env.get("MODE").map(String::as_str), Some("prod"));
    assert_eq!(
        parsed[0].headers.get("Authorization").map(String::as_str),
        Some("Bearer secret")
    );

    let count = export_shareable_decls(&parsed, proj.path()).expect("export");
    assert_eq!(count, 1);

    let merged = load_merged_decls(cfg.path(), proj.path());
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].name, "docs");
    assert_eq!(merged[0].env.get("MODE").map(String::as_str), Some("prod"));
    assert!(!merged[0].env.contains_key("API_TOKEN"));
    assert!(merged[0].headers.is_empty());

    // 프로젝트 선언과 사용자 선언이 겹치면 프로젝트 선언이 우선함.
    let user_decl = McpServerDecl {
        name: "docs".to_owned(),
        transport: "stdio".to_owned(),
        command: "old-cmd".to_owned(),
        env: BTreeMap::new(),
        ..Default::default()
    };
    let user_json = serde_json::json!([{
        "name": user_decl.name,
        "transport": user_decl.transport,
        "command": user_decl.command
    }]);
    std::fs::write(
        snap_core::tools::mcp::servers_path(cfg.path()),
        user_json.to_string(),
    )
    .expect("write user mcp");
    let overridden = load_merged_decls(cfg.path(), proj.path());
    assert_eq!(overridden.len(), 1);
    assert_eq!(overridden[0].command, "npx");
}
