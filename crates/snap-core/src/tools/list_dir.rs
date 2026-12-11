//! `list_dir` 도구. 시작 폴더와 하위를 나열함.
//! 고정 제외(`.git`·`target`)와 숨김 항목은 거름.

use serde_json::Value;
use serde_json::json;

use crate::consts::search::LIST_MAX_ENTRIES;
use crate::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use crate::locale::file::FILE_READ_FAILED;
use crate::locale::search::SEARCH_EXCLUDED_NOTE;
use crate::locale::search::SEARCH_LIST_COUNT;
use crate::locale::search::SEARCH_LIST_OMITTED;
use crate::locale::search::SEARCH_SCHEMA_PATH;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_root;
use crate::tools::truncate_outcome;
use crate::tools::walk::relative;
use crate::tools::walk::walker;

/// `list_dir` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct ListDir;

#[async_trait::async_trait]
impl Tool for ListDir {
    fn name(&self) -> &str {
        "list_dir"
    }

    fn description(&self) -> &str {
        "작업 폴더와 하위를 나열함. .git·target과 숨김 항목은 빼고 결과는 상한으로 자름"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SEARCH_SCHEMA_PATH},
            },
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let root = match guarded_root(context, arguments) {
            Ok(root) => root,
            Err(outcome) => return outcome,
        };
        if !root.is_dir() {
            return failure(format!("{FILE_READ_FAILED}: {}", root.display()));
        }
        truncate_outcome(&listing_text(&root), SEARCH_MAX_OUTPUT_CHARS)
    }
}

/// 시작 폴더 아래 항목 경로를 상한까지 모아 나열 본문으로 조립.
/// 시작 폴더는 목록에서 제외. 상한 초과 수는 안내에 붙임.
fn listing_text(root: &std::path::Path) -> String {
    let paths = collect_paths(root);
    let shown = paths.len().min(LIST_MAX_ENTRIES);
    let omitted = paths.len() - shown;
    let body = paths
        .iter()
        .take(shown)
        .map(|path| relative(root, path).display().to_string())
        .collect::<Vec<String>>()
        .join("\n");
    let header = format!(
        "{SEARCH_LIST_COUNT}: {}\n{SEARCH_LIST_OMITTED}: {omitted}\n{SEARCH_EXCLUDED_NOTE}",
        paths.len()
    );
    format!("{header}\n{body}")
}

/// 시작 폴더 아래 항목 경로를 순서대로 모음. 시작 폴더 자체는 뺌.
fn collect_paths(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    walker(root)
        .build()
        .flatten()
        .filter(|entry| entry.path() != root)
        .map(|entry| entry.path().to_path_buf())
        .collect()
}
