//! `web_fetch` 도구 선언. 메타데이터·스키마와 인자 검사를 맡음. 실행은 브리지가 이음.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::MAX_BYTES_KEY;
use crate::consts::arguments::URL_KEY;
use crate::consts::limits::WEB_MAX_BYTES;
use crate::consts::web::WEB_FETCH_TOOL_NAME;
use crate::locale::web::WEB_FETCH_DESCRIPTION;
use crate::locale::web::WEB_SCHEMA_MAX_BYTES;
use crate::locale::web::WEB_SCHEMA_URL;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::support::arguments::positive_number;
use crate::tools::support::texts::invalid_number_failure;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::web::bridge;

/// `web_fetch` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct WebFetch;

impl WebFetch {
    /// 통합 시험용 모의 루프백 서버 허용 실행 경로. 제품 `Tool::execute`는 항상 루프백을 차단함.
    #[doc(hidden)]
    pub async fn execute_allowing_loopback(
        &self,
        context: &ToolContext<'_>,
        arguments: &Value,
    ) -> ToolOutcome {
        let Some(url) = arguments.get(URL_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(URL_KEY);
        };
        let Some(max_bytes) = positive_number(arguments, MAX_BYTES_KEY, WEB_MAX_BYTES) else {
            return invalid_number_failure(MAX_BYTES_KEY);
        };
        bridge::fetch_outcome_with_policy(context, url.trim(), max_bytes, true).await
    }
}

#[async_trait::async_trait]
impl Tool for WebFetch {
    fn name(&self) -> &str {
        WEB_FETCH_TOOL_NAME
    }

    fn description(&self) -> &str {
        WEB_FETCH_DESCRIPTION.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": WEB_SCHEMA_URL},
                "max_bytes": {"type": ["integer", "string"], "description": WEB_SCHEMA_MAX_BYTES},
            },
            "required": ["url"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(url) = arguments.get(URL_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(URL_KEY);
        };
        let Some(max_bytes) = positive_number(arguments, MAX_BYTES_KEY, WEB_MAX_BYTES) else {
            return invalid_number_failure(MAX_BYTES_KEY);
        };
        bridge::fetch_outcome(context, url.trim(), max_bytes).await
    }
}
