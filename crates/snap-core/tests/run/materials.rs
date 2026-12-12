//! 단발 실행 시험 재료 조립. 설정·도구 목록·루프 입력을 만들어 제공.

use std::path::Path;

use snap_core::config::config_from_str;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;

use crate::fake_tool::FakeTool;

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub fn config() -> snap_core::config::Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 성공 결과를 내는 가짜 도구를 등록한 목록.
pub fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let tool = FakeTool::new(
        "fake_tool",
        false,
        ToolOutcome::Success {
            content: "도구 결과".to_owned(),
        },
    );
    let _ = registry.register(Box::new(tool));
    registry
}

/// 루프 입력. 과제 원문과 규범 본문만 담김.
pub fn request() -> snap_core::agent::LoopRequest {
    snap_core::agent::LoopRequest::new("test-model", "과제", "규범", Path::new("."))
}
