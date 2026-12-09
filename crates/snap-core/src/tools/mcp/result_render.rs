//! MCP 도구 호출 결과를 `ToolOutcome`으로 옮기는 창구.
//!
//! 서버가 오류 결과로 답했으면 실패 한 줄, 아니면 내용 블록을 이어 붙인 성공 결과를 만듦.
//! 내용 블록의 이미지·오디오·리소스는 본문에 담지 않고 텍스트 블록만 이어 붙임.

use rmcp::model::CallToolResult;
use rmcp::model::ContentBlock;

use crate::locale::mcp::MCP_RESULT_ERROR;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;

/// MCP 호출 결과를 도구 결과로 옮김. 서버 오류 표시가 있으면 실패 한 줄.
#[must_use]
pub fn outcome_of(result: &CallToolResult) -> ToolOutcome {
    if result.is_error == Some(true) {
        return failure(MCP_RESULT_ERROR.to_owned());
    }
    let content = join_text(&result.content);
    if content.is_empty() {
        return success(String::new());
    }
    success(content)
}

/// 내용 블록에서 텍스트만 뽑아 한 덩어리로 이어 붙임. 블록 구분은 줄바꿈 하나.
#[must_use]
pub fn join_text(blocks: &[ContentBlock]) -> String {
    let mut joined = String::new();
    for block in blocks {
        let ContentBlock::Text(text) = block else {
            continue;
        };
        if !joined.is_empty() {
            joined.push('\n');
        }
        joined.push_str(&text.text);
    }
    joined
}
