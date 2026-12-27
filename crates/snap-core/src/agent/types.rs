//! 루프가 쓰는 역할·기록 메시지·도구 호출 타입.

use serde_json::Value;

use crate::llm::ChatMessage;
use crate::llm::ToolCall;

/// 루프가 쓰는 네 가지 메시지 역할.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// 규범·지시 역할.
    System,

    /// 사용자 과제·추가 지시 역할.
    User,

    /// 모델 응답 역할.
    Assistant,

    /// 도구 결과 역할.
    Tool,
}

impl Role {
    /// 요청 본문에 넣는 역할 이름.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
        }
    }
}

/// 기록에 남기는 도구 호출 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedToolCall {
    /// 서버가 준 호출 id. 없으면 순서로만 매김.
    pub id: Option<String>,

    /// 호출한 도구 이름.
    pub name: String,

    /// 서버에서 받은 인자 JSON 원문.
    pub arguments: String,
}

impl RecordedToolCall {
    /// 호출 id·이름·인자 원문으로 기록 만들기.
    pub fn new(id: Option<String>, name: &str, arguments: &str) -> Self {
        Self {
            id,
            name: name.to_owned(),
            arguments: arguments.to_owned(),
        }
    }
}

impl From<&ToolCall> for RecordedToolCall {
    /// 델타 복원 결과를 기록용으로 옮김.
    fn from(call: &ToolCall) -> Self {
        Self {
            id: call.id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
        }
    }
}

/// 대화 메시지 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedMessage {
    /// 메시지 역할.
    pub role: Role,

    /// 본문 텍스트.
    pub content: String,

    /// 어시스턴트 응답의 도구 호출 목록. 그 밖의 역할은 빈 목록.
    pub tool_calls: Vec<RecordedToolCall>,

    /// 사용자 첨부 이미지 콘텐츠 블록 목록. 그 밖의 역할과 첨부 없는 경우는 없음.
    pub attachments: Option<Value>,
}

impl RecordedMessage {
    /// 역할·본문·호출 목록으로 메시지 만들기. 첨부는 없음.
    pub fn new(role: Role, content: &str, tool_calls: &[RecordedToolCall]) -> Self {
        Self {
            role,
            content: content.to_owned(),
            tool_calls: tool_calls.to_vec(),
            attachments: None,
        }
    }

    /// 역할·본문·첨부 이미지 블록으로 메시지 만들기. 호출 목록은 빈 목록.
    #[must_use]
    pub fn with_attachments(role: Role, content: &str, attachments: Option<Value>) -> Self {
        Self {
            role,
            content: content.to_owned(),
            tool_calls: Vec::new(),
            attachments,
        }
    }

    /// 요청 본문용 메시지로 옮김. 호출 목록과 첨부는 본문으로 그대로 옮김.
    pub fn chat_message(&self) -> ChatMessage {
        ChatMessage {
            role: self.role.as_str().to_owned(),
            content: self.content.clone(),
            attachments: self.attachments.clone(),
        }
    }
}
