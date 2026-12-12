//! 업로드 실행 브리지. 런타임 위에서 보내기를 돌리고 결과를 돌려줌.

use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::web::upload::send;

/// 업로드 보내기를 런타임 위에서 돌리고 결과를 돌려줌.
pub async fn upload_outcome(context: &ToolContext<'_>, url: &str, body: Vec<u8>) -> ToolOutcome {
    send::send(url, body, &context.cancel)
        .await
        .unwrap_or_else(|outcome| outcome)
}
