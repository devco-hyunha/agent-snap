//! 스트림 표시 조립. 델타 조각을 본문과 생각으로 나눠 표시 조각으로 만듦.
//! 출력은 하지 않고, 보여 줄 조각 목록만 만듦. 콘솔 배치는 호출부(실행 파일)가 맡음.

use crate::llm::ChunkDelta;
use crate::locale::chat::CHAT_REASONING_MARK;

/// 보여 줄 표시 조각 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLine {
    /// 조각 종류.
    pub kind: DisplayKind,

    /// 보여 줄 본문 텍스트.
    pub text: String,
}

/// 표시 조각 종류. 본문과 생각을 구분함.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayKind {
    /// 응답 본문 조각.
    Content,

    /// 생각 조각(`reasoning`·`reasoning_content`).
    Reasoning,
}

/// 델타 조각 하나를 보여 줄 조각 목록으로 나눔.
/// 본문과 생각을 섞지 않고, 표시할 값이 없으면 빈 목록.
pub fn display_lines_of(chunk: &ChunkDelta) -> Vec<DisplayLine> {
    let mut lines = Vec::new();
    if let Some(text) = text_of(&chunk.content) {
        lines.push(DisplayLine {
            kind: DisplayKind::Content,
            text,
        });
    }
    for reasoning in &chunk.reasoning {
        if let Some(text) = text_of(reasoning) {
            lines.push(DisplayLine {
                kind: DisplayKind::Reasoning,
                text,
            });
        }
    }
    lines
}

/// 필드 하나를 보여 줄 문자열로 옮김. 문자열이 아니면 없음.
fn text_of(field: &crate::llm::FieldText) -> Option<String> {
    match field {
        crate::llm::FieldText::Text(text) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

/// 생각 조각을 구분 표시로 감싼 문장.
pub fn reasoning_marked(text: &str) -> String {
    format!("{CHAT_REASONING_MARK}: {text}")
}
