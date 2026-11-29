//! T1 시험: 등록 목록 조회 책임. 이름 조회와 목록 밖 거부 확인.

use snap_core::tools::ToolRegistry;
use snap_core::tools::success;

use crate::materials::FakeTool;

#[test]
fn registry_finds_registered_tool_by_name() {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(FakeTool::new(
            "read_file",
            false,
            success("본문".to_owned()),
        )))
        .expect("test registers first tool");

    let found = registry.find("read_file");

    assert!(found.is_some(), "registered name is found");
    assert_eq!(registry.len(), 1, "one tool is registered");
}

#[test]
fn registry_returns_none_for_name_outside_list() {
    let registry = ToolRegistry::new();

    assert!(
        registry.find("run_command").is_none(),
        "outside list is none"
    );
    assert!(registry.is_empty(), "empty registry starts empty");
}

#[test]
fn registry_rejects_duplicate_name() {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(FakeTool::new(
            "read_file",
            false,
            success("본문".to_owned()),
        )))
        .expect("test registers first tool");

    let second = registry.register(Box::new(FakeTool::new(
        "read_file",
        true,
        success("본문".to_owned()),
    )));

    assert!(second.is_err(), "duplicate name is rejected");
    assert_eq!(registry.len(), 1, "rejected tool is not added");
}
