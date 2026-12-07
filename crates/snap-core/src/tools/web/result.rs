//! 응답 판정·결과 조립. 텍스트인지 확인하고 상한과 비교해 성공·잘림 결과를 만듦.

use crate::locale::web::WEB_NOT_TEXT;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;
use crate::tools::web::cut;
use crate::tools::web::text;
use crate::tools::web::types::FetchedResponse;

/// 응답을 상한과 비교해 성공·잘림 결과로 만듦.
pub(super) fn result_of(response: FetchedResponse, max_bytes: usize) -> ToolOutcome {
    if !text::is_text_response(response.content_type.as_deref(), &response.bytes) {
        return failure(WEB_NOT_TEXT.to_owned());
    }
    if response.bytes.len() <= max_bytes {
        return success(String::from_utf8_lossy(&response.bytes).into_owned());
    }
    let body = cut::cut_bytes(&response.bytes, max_bytes);
    let text = String::from_utf8_lossy(body);
    ToolOutcome::Truncated {
        content: text.into_owned(),
        truncated_chars: response.bytes.len() - max_bytes,
    }
}
