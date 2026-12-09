//! 쓰기 표시 시험. 도구 트레이트의 `executes_writes` 선언만 확인.

use snap_core::tools::RenameSymbol;
use snap_core::tools::ReplaceSymbol;
use snap_core::tools::Tool;

use crate::materials::symbol_registry;

/// 쓰기 도구는 `executes_writes`가 참이라 등록 목록에서 승인 경로를 탐.
#[test]
fn write_tools_declare_write_execution() {
    assert!(ReplaceSymbol.executes_writes(), "replace_symbol writes");
    assert!(RenameSymbol.executes_writes(), "rename_symbol writes");
}

/// 읽기 도구는 `executes_writes`가 거짓임.
#[test]
fn read_tools_declare_no_writes() {
    let registry = symbol_registry();
    let read_only = registry
        .find("find_symbol")
        .is_some_and(|tool| !tool.executes_writes());

    assert!(read_only, "find_symbol does not write");
}
