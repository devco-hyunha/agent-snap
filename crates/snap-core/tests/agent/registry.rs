//! 도구 등록 재료. 가짜 도구 개수·쓰기 여부·결과를 채운 등록 목록.
//! 가짜 도구 정의는 `tests/tools/materials.rs`를 그대로 재사용함.

use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;

use crate::fake_tool::FakeTool;
use crate::r#loop::materials::TOOL_CONTENT;
use crate::r#loop::materials::TOOL_NAME;

/// 성공 결과를 내는 가짜 도구 하나를 등록한 목록.
pub(crate) fn registry() -> ToolRegistry {
    registry_with(
        false,
        ToolOutcome::Success {
            content: TOOL_CONTENT.to_owned(),
        },
    )
}

/// 가짜 도구를 개수만큼 등록한 목록. 상한 안내 시험 재료.
pub(crate) fn registry_with_count(count: usize) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    for index in 0..count {
        let tool = FakeTool::new(
            &format!("{TOOL_NAME}_{index}"),
            false,
            ToolOutcome::Success {
                content: TOOL_CONTENT.to_owned(),
            },
        );
        let Ok(()) = registry.register(Box::new(tool)) else {
            return registry;
        };
    }
    registry
}

/// 등록 목록에 가짜 도구 하나를 등록함.
pub(crate) fn registry_with(writes: bool, outcome: ToolOutcome) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let tool = FakeTool::new(TOOL_NAME, writes, outcome);
    let Ok(()) = registry.register(Box::new(tool)) else {
        return registry;
    };
    registry
}
