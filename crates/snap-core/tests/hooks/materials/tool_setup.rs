//! 훅 시험의 가짜 도구 등록 재료. 쓰기 여부와 결과를 정한 도구를 등록함.

/// 쓰기 여부와 결과를 정한 가짜 도구 하나를 등록한 목록.
pub fn registry_with_tool(
    name: &str,
    writes: bool,
    content: &str,
) -> snap_core::tools::ToolRegistry {
    let mut registry = snap_core::tools::ToolRegistry::new();
    let tool = crate::tools_fake_tool::FakeTool::new(
        name,
        writes,
        snap_core::tools::success(content.to_owned()),
    );
    let register = registry.register(Box::new(tool));
    assert!(register.is_ok(), "test registers fake tool");
    registry
}
