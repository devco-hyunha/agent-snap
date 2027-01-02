//! 세션용 MCP 도구 등록(동기·비동기 경로).
//! 선언이 있으면 비동기 경로는 `spawn_blocking`으로 런타임 블로킹을 막음.

use std::path::Path;

use crate::config::types::Config;
use crate::run::toolset::build_local_session_registry;
use crate::tools::ToolRegistry;
use crate::tools::load_rules;
use crate::tools::mcp::load_merged_decls;
use crate::tools::mcp::register::register_decls_sync;

/// 세션용 확장 도구 등록 목록(동기 경로).
/// 기본 7종 + `ask_user`·`checkpoint`를 넣고, 설정 플래그에 따라 선택 도구와 MCP 선언을 등록함.
#[must_use]
pub fn build_session_registry(
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
) -> ToolRegistry {
    let mut registry = build_local_session_registry(config, working_dir);
    register_mcp_if_declared(&mut registry, config_dir, working_dir);
    registry
}

/// 세션용 확장 도구 등록 목록(비동기 경로). MCP 선언이 있으면 `spawn_blocking`으로 런타임 블로킹을 막음.
pub async fn build_session_registry_async(
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
) -> ToolRegistry {
    let registry = build_local_session_registry(config, working_dir);
    let decls = load_merged_decls(config_dir, working_dir);
    if decls.is_empty() {
        return registry;
    }
    let rules = load_rules(config_dir).unwrap_or_default();
    let mut registry = registry;
    let joined = tokio::task::spawn_blocking(move || {
        register_decls_sync(&mut registry, &decls, &rules);
        registry
    })
    .await;
    joined.unwrap_or_else(|_| build_local_session_registry(config, working_dir))
}

/// 사용자·프로젝트 MCP 선언이 있을 때만 등록함. 없거나 실패해도 세션을 멈추지 않음.
fn register_mcp_if_declared(registry: &mut ToolRegistry, config_dir: &Path, working_dir: &Path) {
    let decls = load_merged_decls(config_dir, working_dir);
    if decls.is_empty() {
        return;
    }
    let rules = load_rules(config_dir).unwrap_or_default();
    register_decls_sync(registry, &decls, &rules);
}
