//! 턴 로컬 도구 등록 목록 조립 정본. 기본 7종과 선택 도구 그룹(웹·심볼·`execute`)을 모음.
//! MCP 선언 등록은 `toolset_mcp`가 맡음.

use std::path::Path;

use crate::config::types::Config;
use crate::tools::AskUser;
use crate::tools::CheckpointTool;
use crate::tools::CtxResume;
use crate::tools::CtxSearch;
use crate::tools::DeleteFile;
use crate::tools::EditFile;
use crate::tools::ExecuteScript;
use crate::tools::FileDiagnostics;
use crate::tools::FileSymbols;
use crate::tools::FindDeclaration;
use crate::tools::FindRefs;
use crate::tools::FindSymbol;
use crate::tools::GlobPaths;
use crate::tools::GrepText;
use crate::tools::ListDir;
use crate::tools::MemoryDelete;
use crate::tools::MemoryWrite;
use crate::tools::MoveFile;
use crate::tools::ReadFile;
use crate::tools::RenameSymbol;
use crate::tools::ReplaceSymbol;
use crate::tools::RunCommand;
use crate::tools::ToolRegistry;
use crate::tools::WebFetch;
use crate::tools::WebSearch;
use crate::tools::WebWrite;
use crate::tools::WriteFile;

/// 실행에 등록할 기본 도구 목록. 읽기 4종 + 쓰기 2종 + 명령 1종.
#[must_use]
pub fn build_registry() -> ToolRegistry {
    let mut registry = build_read_only_registry();
    let _ = registry.register(Box::new(WriteFile));
    let _ = registry.register(Box::new(EditFile));
    let _ = registry.register(Box::new(RunCommand));
    registry
}

/// MCP를 제외한 세션용 로컬 도구 등록 목록 조립.
pub(super) fn build_local_session_registry(config: &Config, _working_dir: &Path) -> ToolRegistry {
    let mut registry = build_registry();
    let _ = registry.register(Box::new(DeleteFile));
    let _ = registry.register(Box::new(MoveFile));
    let _ = registry.register(Box::new(AskUser));
    let _ = registry.register(Box::new(CheckpointTool));
    let _ = registry.register(Box::new(CtxSearch));
    let _ = registry.register(Box::new(CtxResume));
    let _ = registry.register(Box::new(MemoryWrite));
    let _ = registry.register(Box::new(MemoryDelete));
    if config.agent.enable_web_tools {
        register_web_tools(&mut registry);
    }
    if config.agent.enable_symbol_tools {
        register_symbol_tools(&mut registry);
    }
    if config.agent.enable_execute_tool {
        let mut exec_reg = build_registry();
        let _ = exec_reg.register(Box::new(DeleteFile));
        let _ = exec_reg.register(Box::new(MoveFile));
        let _ = registry.register(Box::new(ExecuteScript::new(exec_reg)));
    }
    registry
}

/// 읽기 전용 4종 목록. 기본 목록과 `execute` 내부 목록이 공유함.
fn build_read_only_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let _ = registry.register(Box::new(ReadFile));
    let _ = registry.register(Box::new(GrepText));
    let _ = registry.register(Box::new(GlobPaths));
    let _ = registry.register(Box::new(ListDir));
    registry
}

/// 웹 도구 3종 등록.
fn register_web_tools(registry: &mut ToolRegistry) {
    let _ = registry.register(Box::new(WebFetch));
    let _ = registry.register(Box::new(WebSearch::new()));
    let _ = registry.register(Box::new(WebWrite));
}

/// 심볼 도구 7종 등록.
fn register_symbol_tools(registry: &mut ToolRegistry) {
    let _ = registry.register(Box::new(FileDiagnostics));
    let _ = registry.register(Box::new(FileSymbols));
    let _ = registry.register(Box::new(FindDeclaration));
    let _ = registry.register(Box::new(FindRefs));
    let _ = registry.register(Box::new(FindSymbol));
    let _ = registry.register(Box::new(RenameSymbol));
    let _ = registry.register(Box::new(ReplaceSymbol));
}
