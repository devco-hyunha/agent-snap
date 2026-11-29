//! 메시지 기록 자리. 시스템·사용자·어시스턴트·도구 결과를 순서대로 쌓는 로직만 담음.

use crate::agent::prompt::system_text;
use crate::agent::types::RecordedMessage;
use crate::agent::types::RecordedToolCall;
use crate::agent::types::Role;
use crate::consts::request::TOOL_CALL_ID_KEY;
use crate::llm::ChatMessage;

/// 시스템·사용자·어시스턴트·도구 결과를 순서대로 쌓은 기록.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageRecord {
    /// 쌓인 메시지. 추가 순서를 그대로 유지함.
    messages: Vec<RecordedMessage>,
}

impl MessageRecord {
    /// 빈 기록.
    pub const fn new() -> Self {
        Self {
            messages: Vec::new(),
        }
    }

    /// 메시지 추가 순서대로 읽기.
    pub fn messages(&self) -> &[RecordedMessage] {
        &self.messages
    }

    /// 규범·AGENTS.md 원문·사용자 과제를 순서대로 쌓음.
    pub fn start(&mut self, norms: &str, project_rules: Option<&str>, task: &str) {
        let system = system_text(norms, project_rules);
        self.add(Role::System, &system, &[]);
        self.add(Role::User, task, &[]);
    }

    /// 어시스턴트 응답을 쌓음. 도구 호출 목록을 함께 남김.
    pub fn push_assistant(&mut self, content: &str, tool_calls: &[RecordedToolCall]) {
        self.add(Role::Assistant, content, tool_calls);
    }

    /// 도구 결과를 `role: tool` + `tool_call_id`로 쌓음.
    ///
    /// 02-5 `ChatMessage`는 역할과 본문만 받아 id 칸이 없어, id를 본문 앞줄에 붙여 남김.
    pub fn push_tool_result(&mut self, call: &RecordedToolCall, content: &str) {
        let id = call.id.as_deref().unwrap_or(call.name.as_str());
        self.add(
            Role::Tool,
            &format!("{TOOL_CALL_ID_KEY}{id}\n{content}"),
            &[],
        );
    }

    /// 메시지 하나를 추가 순서대로 넣음.
    fn add(&mut self, role: Role, content: &str, tool_calls: &[RecordedToolCall]) {
        self.messages
            .push(RecordedMessage::new(role, content, tool_calls));
    }

    /// 기록을 요청 본문용 메시지로 옮김.
    pub fn chat_messages(&self) -> Vec<ChatMessage> {
        self.messages
            .iter()
            .map(|message| ChatMessage {
                role: message.role.as_str().to_owned(),
                content: message.content.clone(),
            })
            .collect()
    }
}
