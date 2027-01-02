//! `web_write` 도구 선언. 메타데이터·스키마와 인자 검사를 맡음. 실행은 업로드 브리지가 이음.
//! 승인 판별은 루프의 승인 계약(`executes_writes`가 참이면 승인자 전)이 맡음.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::URL_KEY;
use crate::consts::web::WEB_WRITE_TOOL_NAME;
use crate::locale::web::WEB_SCHEMA_PATH;
use crate::locale::web::WEB_SCHEMA_URL_WRITE;
use crate::locale::web::WEB_WRITE_DESCRIPTION;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::web::upload;

/// `web_write` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct WebWrite;

#[async_trait::async_trait]
impl Tool for WebWrite {
    fn name(&self) -> &str {
        WEB_WRITE_TOOL_NAME
    }

    fn description(&self) -> &str {
        WEB_WRITE_DESCRIPTION.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": WEB_SCHEMA_URL_WRITE},
                "path": {"type": "string", "description": WEB_SCHEMA_PATH},
            },
            "required": ["url", "path"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(url) = arguments.get(URL_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(URL_KEY);
        };
        let path = match upload::guarded_upload_path(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let Ok(body) = std::fs::read(&path) else {
            return upload::failed();
        };
        upload::upload_outcome(context, url.trim(), body).await
    }
}
