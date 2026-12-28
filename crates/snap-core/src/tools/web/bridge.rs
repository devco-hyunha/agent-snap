//! 실행 브리지. 런타임 위에서 가져오기를 돌리고 판정 결과로 만듦.

use crate::locale::web::WEB_FETCH_FAILED;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::web::{fetch, result};

/// 런타임 위에서 가져오기를 돌리고 결과를 잘림 규칙으로 만듦.
pub(super) async fn fetch_outcome(
    context: &ToolContext<'_>,
    url: &str,
    max_bytes: usize,
) -> ToolOutcome {
    fetch_outcome_with_policy(context, url, max_bytes, false).await
}

/// 정책을 지정해 가져오기를 돌리고 결과를 잘림 규칙으로 만듦.
pub(super) async fn fetch_outcome_with_policy(
    context: &ToolContext<'_>,
    url: &str,
    max_bytes: usize,
    allow_loopback: bool,
) -> ToolOutcome {
    let cancel = context.cancel.clone();
    let Ok(response) = fetch::fetch_with_policy(url, &cancel, allow_loopback).await else {
        return failure(WEB_FETCH_FAILED.to_owned());
    };
    result::result_of(response, max_bytes)
}
