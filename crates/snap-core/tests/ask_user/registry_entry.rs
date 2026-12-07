//! 도구 등록 참여 시험. `ToolRegistry` 관례대로 등록·이름 조회가 되는 것을 확인한다.

use snap_core::tools::AskUser;
use snap_core::tools::ToolRegistry;

/// `ask_user`는 기존 등록 관례로 등록되고 이름으로 조회됨.
#[allow(clippy::expect_used)]
#[test]
fn ask_user_registers_and_finds_by_name() {
    let mut registry = ToolRegistry::new();
    let register = registry.register(Box::new(AskUser));
    assert!(register.is_ok(), "registry accepts ask_user");

    let found = registry.find("ask_user");
    assert!(found.is_some(), "ask_user is found by its name");
}

/// 같은 이름 재등록은 거부됨(등록 목록 한곳 정본 규칙).
#[allow(clippy::expect_used)]
#[test]
fn duplicate_registration_is_rejected() {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(AskUser))
        .expect("first registration succeeds");
    let second = registry.register(Box::new(AskUser));
    assert!(second.is_err(), "duplicate name is rejected");
}
