//! `execute` 시험용 쓰기 판정 도구 재료. 읽기 도구 이름에 쓰기 판정만 얹음.

use serde_json::Value;

use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use snap_core::tools::ToolRegistry;
use snap_core::tools::success;

/// 1차 허용 목록 안 이름(`read_file`)에 쓰기 판정 참을 얹은 도구.
///
/// 쓰기 판정 경로만 타게 만드는 시험 재료. 실행되면 문구 하나로 표시.
pub struct WriterReadTool;

/// 실행이 실제로 돌았음을 시험이 읽는 표시 문구.
pub const WRITER_RAN_MARK: &str = "writer-ran";

#[async_trait::async_trait]
impl Tool for WriterReadTool {
    fn name(&self) -> &str {
        // 허용 목록 안 이름이라야 쓰기 분기의 첫 관문을 지남.
        "read_file"
    }

    fn description(&self) -> &str {
        "시험용 쓰기 판정 도구"
    }

    fn schema(&self) -> Value {
        serde_json::json!({"type": "object", "properties": {"path": {"type": "string"}}})
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, _context: &ToolContext<'_>, _arguments: &Value) -> ToolOutcome {
        success(WRITER_RAN_MARK.to_owned())
    }
}

/// 쓰기 판정 도구를 등록한 목록. 스크립트 경로 쓰기 분기 시험이 씀.
#[allow(clippy::expect_used)]
pub fn registry_with_writer_tool() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(WriterReadTool))
        .expect("test registers the writer test tool");
    registry
}
