//! `memory_write` 도구. 설정 홈 프로젝트별 메모리 폴더에 기억 저장·색인 갱신.

use serde_json::Value;
use serde_json::json;

use crate::agent::memory::paths::memory_dir_for_project;
use crate::agent::memory::write_helpers::agents_overlap_warning;
use crate::agent::memory::write_helpers::is_safe_memory_name;
use crate::agent::memory::write_helpers::upsert_memory_index;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::has_secret_fragment;
use crate::tools::success;

/// 프로젝트별 메모리 쓰기·갱신 도구(승인 게이트 경유).
pub struct MemoryWrite;

#[async_trait::async_trait]
impl Tool for MemoryWrite {
    fn name(&self) -> &str {
        "memory_write"
    }

    fn description(&self) -> &str {
        "설정 홈 프로젝트별 메모리 폴더에 기억 파일을 저장하고 MEMORY.md 색인을 갱신"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "메모리 파일 이름(예: build-rules.md)"},
                "summary": {"type": "string", "description": "MEMORY.md 색인에 적을 한 줄 요약"},
                "content": {"type": "string", "description": "저장할 메모리 본문"}
            },
            "required": ["name", "summary", "content"]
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
        let Some(summary) = arguments.get("summary").and_then(Value::as_str) else {
            return failure("summary 인자가 필요함".to_owned());
        };
        let Some(content) = arguments.get("content").and_then(Value::as_str) else {
            return failure("content 인자가 필요함".to_owned());
        };
        if !is_safe_memory_name(name) {
            return failure("유효하지 않은 메모리 파일 이름".to_owned());
        }
        if has_secret_fragment(content) || has_secret_fragment(summary) {
            return failure("비밀 조각이 포함된 내용은 메모리에 저장할 수 없음".to_owned());
        }
        let memory_dir = memory_dir_for_project(context.config_dir, context.working_dir);
        if std::fs::create_dir_all(&memory_dir).is_err() {
            return failure("메모리 폴더 생성 실패".to_owned());
        }
        if std::fs::write(memory_dir.join(name), content).is_err() {
            return failure("메모리 파일 저장 실패".to_owned());
        }
        upsert_memory_index(&memory_dir, name, summary);
        let warn = agents_overlap_warning(context.working_dir, summary);
        success(format!("메모리 저장 완료: {name}{warn}"))
    }
}
