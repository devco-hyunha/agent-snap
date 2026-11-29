//! 루프가 쓰는 대화 타입 자리. 역할·기록 메시지·도구 호출 필드만 담음.

use crate::llm::ToolCall;

/// 대화 메시지 역할 자리. 1안 경로가 쓰는 네 역할만 다룸.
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
    /// 요청 본문에 담는 역할 이름.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
        }
    }
}

/// 어시스턴트 응답이 담는 도구 호출 하나. 기록에 남기는 형태.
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
    /// 02-3 델타 복원 결과를 기록용으로 옮김.
    fn from(call: &ToolCall) -> Self {
        Self {
            id: call.id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
        }
    }
}

/// 대화 메시지 하나. 역할·본문·어시스턴트 도구 호출 목록.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedMessage {
    /// 메시지 역할.
    pub role: Role,

    /// 본문 텍스트.
    pub content: String,

    /// 어시스턴트 응답의 도구 호출 목록. 그 밖의 역할은 빈 목록.
    pub tool_calls: Vec<RecordedToolCall>,
}

impl RecordedMessage {
    /// 역할·본문·호출 목록으로 메시지 만들기.
    pub fn new(role: Role, content: &str, tool_calls: &[RecordedToolCall]) -> Self {
        Self {
            role,
            content: content.to_owned(),
            tool_calls: tool_calls.to_vec(),
        }
    }
}
