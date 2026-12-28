//! 선언 목록을 등록 목록에 참여시키는 조립. 서버별 연결 브리지와 도구 등록을 맡음.
//! 선언마다 전용 스레드 브리지로 세션을 열고, 세션이 밝힌 도구 하나당 `McpTool` 하나를 등록 목록에 넣음.

use std::sync::Arc;

use crate::tools::RuleRow;
use crate::tools::ToolRegistry;
use crate::tools::mcp::decl::McpServerDecl;
use crate::tools::mcp::session_bridge;
use crate::tools::mcp::tool::McpTool;

/// 선언 목록과 규칙 목록으로 등록 목록에 MCP 도구를 더함.
/// 연결에 실패한 서버는 건너뛰고 나머지는 도구별로 등록.
pub async fn register_decls(
    registry: &mut ToolRegistry,
    decls: &[McpServerDecl],
    rules: &[RuleRow],
) {
    register_decls_sync(registry, decls, rules);
}

/// 동기 컨텍스트용 MCP 선언 등록. 연결 실패·중복 이름은 건너뛰고 세션을 막지 않음.
pub fn register_decls_sync(
    registry: &mut ToolRegistry,
    decls: &[McpServerDecl],
    rules: &[RuleRow],
) {
    for decl in decls {
        // 브리지는 전용 스레드 런타임에서 연결·목록 조회를 끝내고 준비 결과를 보내므로
        // 여기서는 도구 목록이 딸린 브리지 받음만 기다림.
        let Ok(bridge) = session_bridge::connect(decl) else {
            continue;
        };
        let bridge = Arc::new(bridge);
        let rules = Arc::new(rules.to_vec());
        for tool in bridge.tools() {
            let mcp_tool = McpTool {
                name: tool.name.to_string(),
                description: tool
                    .description
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                schema: serde_json::to_value(&tool.input_schema)
                    .unwrap_or_else(|_| serde_json::json!({"type": "object"})),
                writes: tool
                    .annotations
                    .as_ref()
                    .and_then(|annotations| annotations.read_only_hint)
                    .is_none_or(|read_only| !read_only),
                server: decl.clone(),
                bridge: Arc::clone(&bridge),
                rules: Arc::clone(&rules),
            };
            // 이름 중복은 등록 목록이 거부. 그 도구는 건너뛰고 나머지는 계속 등록.
            if registry.register(Box::new(mcp_tool)).is_err() {
                continue;
            }
        }
    }
}
