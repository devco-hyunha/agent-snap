//! `web_search` 도구 선언. 메타데이터·스키마·인자 검사·호출 상한 판정을 맡음. 실행은 `search`가 이음.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::MAX_RESULTS_KEY;
use crate::consts::arguments::QUERY_KEY;
use crate::consts::search_web::WEB_SEARCH_DEFAULT_RESULTS;
use crate::consts::search_web::WEB_SEARCH_TOOL_NAME;
use crate::locale::web::WEB_SEARCH_DESCRIPTION;
use crate::locale::web::WEB_SEARCH_LIMIT_EXCEEDED;
use crate::locale::web::WEB_SEARCH_SCHEMA_MAX_RESULTS;
use crate::locale::web::WEB_SEARCH_SCHEMA_QUERY;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::support::arguments::positive_number;
use crate::tools::support::texts::invalid_number_failure;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::web::search;

/// `web_search` 도구. 호출 상한을 도구 안에 들고 세션 단위 호출 수를 감쌈.
pub struct WebSearch {
    /// 세션 안 호출 횟수를 세는 상한 판정기.
    limit: search::CallLimit,
}

impl Default for WebSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSearch {
    /// 빈 상한 판정기로 도구를 만듦.
    pub const fn new() -> Self {
        Self {
            limit: search::CallLimit::NEW,
        }
    }
}

#[async_trait::async_trait]
impl Tool for WebSearch {
    fn name(&self) -> &str {
        WEB_SEARCH_TOOL_NAME
    }

    fn description(&self) -> &str {
        WEB_SEARCH_DESCRIPTION.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {"type": "string", "description": WEB_SEARCH_SCHEMA_QUERY},
                "max_results": {"type": ["integer", "string"], "description": WEB_SEARCH_SCHEMA_MAX_RESULTS},
            },
            "required": ["query"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(query) = arguments.get(QUERY_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(QUERY_KEY);
        };
        let Some(max_results) =
            positive_number(arguments, MAX_RESULTS_KEY, WEB_SEARCH_DEFAULT_RESULTS)
        else {
            return invalid_number_failure(MAX_RESULTS_KEY);
        };
        if self.limit.exceed() {
            return failure(WEB_SEARCH_LIMIT_EXCEEDED.to_owned());
        }
        search::run_search(context, query.trim(), max_results).await
    }
}
