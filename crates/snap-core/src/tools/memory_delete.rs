//! `memory_delete` 도구. 설정 홈 프로젝트별 메모리 파일 및 색인 항목 삭제.

use serde_json::Value;
use serde_json::json;

use crate::agent::memory::paths::memory_dir_for_project;
use crate::agent::memory::write_helpers::is_safe_memory_name;
use crate::agent::memory::write_helpers::remove_memory_index;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;

/// 프로젝트별 메모리 삭제 도구(승인 게이트 경유).
pub struct MemoryDelete;

#[async_trait::async_trait]
impl Tool for MemoryDelete {
    fn name(&self) -> &str {
        "memory_delete"
    }

    fn description(&self) -> &str {
        "설정 홈 프로젝트별 메모리 폴더에서 지정 기억 파일과 MEMORY.md 색인 항목을 삭제"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "삭제할 메모리 파일 이름"}
            },
            "required": ["name"]
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(name) = arguments.get("name").and_then(Value::as_str) else {
            return failure("name 인자가 필요함".to_owned());
        };
        if !is_safe_memory_name(name) {
            return failure("유효하지 않은 메모리 파일 이름".to_owned());
        }
        let memory_dir = memory_dir_for_project(context.config_dir, context.working_dir);
        let target = memory_dir.join(name);
        if target.is_file() && std::fs::remove_file(&target).is_err() {
            return failure("메모리 파일 삭제 실패".to_owned());
        }
        remove_memory_index(&memory_dir, name);
        success(format!("메모리 삭제 완료: {name}"))
    }
}
