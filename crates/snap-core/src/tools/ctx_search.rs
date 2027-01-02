//! `ctx_search` 도구. 현재 세션 저널에서 BM25+MMR로 과거 원문 회수.

use serde_json::Value;
use serde_json::json;

use crate::context::JournalKind;
use crate::context::JournalStore;
use crate::context::JsonlJournalStore;
use crate::context::recall::search_journal;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;

/// 세션 저널 검색 도구.
pub struct CtxSearch;

#[async_trait::async_trait]
impl Tool for CtxSearch {
    fn name(&self) -> &str {
        "ctx_search"
    }

    fn description(&self) -> &str {
        "현재 세션 저널에서 과거 요청·결정·오류·편집 원문을 BM25+MMR로 검색"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {"type": "string", "description": "검색할 키워드 또는 심볼·오류 문구"},
                "kind": {
                    "type": "string",
                    "enum": ["prompt", "decision", "edit", "toolerror", "index"],
                    "description": "특정 저널 종류로 좁힐 때 지정(선택)"
                }
            },
            "required": ["query"]
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(query) = arguments.get("query").and_then(Value::as_str) else {
            return failure("query 인자가 필요함".to_owned());
        };
        let kind_filter = arguments
            .get("kind")
            .and_then(Value::as_str)
            .and_then(parse_kind);
        let store = JsonlJournalStore::for_session(context.working_dir, context.session_id());
        let rows = match store.load_all() {
            Ok(rows) => rows,
            Err(err) => return failure(err.to_string()),
        };
        let filtered: Vec<_> = match kind_filter {
            Some(kind) => rows.into_iter().filter(|r| r.kind == kind).collect(),
            None => rows,
        };
        let hits = search_journal(&filtered, query);
        if hits.is_empty() {
            return success("일치하는 저널 기록 없음".to_owned());
        }
        let lines: Vec<String> = hits
            .into_iter()
            .map(|h| format!("#{} (turn {}): {}", h.row.seq, h.row.turn, h.row.body))
            .collect();
        success(lines.join("\n"))
    }
}

/// 문자열을 저널 종류로 변환.
fn parse_kind(raw: &str) -> Option<JournalKind> {
    match raw {
        "prompt" => Some(JournalKind::Prompt),
        "decision" => Some(JournalKind::Decision),
        "edit" => Some(JournalKind::Edit),
        "toolerror" | "toolerr" => Some(JournalKind::ToolError),
        "index" => Some(JournalKind::Index),
        _ => None,
    }
}
