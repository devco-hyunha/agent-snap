//! 승인 경로 시험의 도구 재료. 쓰기 판정을 정하는 가짜 도구 등록 목록을 조립함.

use serde_json::json;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;

/// 쓰기 판정을 테스트가 정하는 가짜 도구. 실행은 성공 결과를 돌려줌.
struct FakeWriteTool {
    /// 쓰기 판정 값. 거기에 맞춰 승인 게이트가 결정됨.
    writes: bool,
}

#[async_trait::async_trait]
impl Tool for FakeWriteTool {
    fn name(&self) -> &str {
        "fake_write"
    }

    fn description(&self) -> &str {
        "시험용 쓰기 도구"
    }

    fn schema(&self) -> serde_json::Value {
        json!({"type": "object"})
    }

    fn executes_writes(&self) -> bool {
        self.writes
    }

    async fn execute(
        &self,
        _context: &ToolContext<'_>,
        _arguments: &serde_json::Value,
    ) -> ToolOutcome {
        ToolOutcome::Success {
            content: "ran".into(),
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// 쓰기 판정을 정하는 도구 하나로 등록 목록을 만듦.
#[allow(clippy::expect_used)]
pub fn registry_with(writes: bool) -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(FakeWriteTool { writes }))
        .expect("test registers tool");
    registry
}
