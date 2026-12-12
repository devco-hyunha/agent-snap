//! 심볼 시험용 읽기 도구 등록 목록 조립. 쓰기 도구는 `write_setup`이 따로 등록.

use snap_core::tools::FileDiagnostics;
use snap_core::tools::FileSymbols;
use snap_core::tools::FindDeclaration;
use snap_core::tools::FindRefs;
use snap_core::tools::FindSymbol;
use snap_core::tools::ToolRegistry;

/// 읽기 도구 5종이 등록된 등록 목록. 쓰기 도구 미포함.
#[allow(clippy::expect_used)]
pub fn symbol_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(FindSymbol))
        .expect("test registers find_symbol");
    registry
        .register(Box::new(FileSymbols))
        .expect("test registers file_symbols");
    registry
        .register(Box::new(FindRefs))
        .expect("test registers find_refs");
    registry
        .register(Box::new(FindDeclaration))
        .expect("test registers find_declaration");
    registry
        .register(Box::new(FileDiagnostics))
        .expect("test registers file_diagnostics");
    registry
}
