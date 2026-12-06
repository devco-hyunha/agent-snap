//! `execute` 도구 등록 재료. 읽기 전용 4종과 `execute`를 함께 등록한 목록을 만듦.

use snap_core::tools::ExecuteScript;
use snap_core::tools::ToolRegistry;

/// 읽기 전용 4종과 `execute`를 등록한 목록. 기록 연결 시험이 씀.
#[allow(clippy::expect_used)]
pub fn registry_with_execute() -> ToolRegistry {
    let registry = crate::tools::read_only_registry();
    let mut with_execute = ToolRegistry::new();
    with_execute
        .register(Box::new(ExecuteScript::new(registry)))
        .expect("test registers execute");
    with_execute
}
