//! 시스템·사용자·어시스턴트·도구 결과를 순서대로 쌓음.
//! 시작·첨부·이전 턴 재주입 메서드는 `record_start`가 맡음.

use crate::agent::types::RecordedMessage;
use crate::agent::types::RecordedToolCall;
use crate::agent::types::Role;
use crate::llm::ChatMessage;

/// 시스템·사용자·어시스턴트·도구 결과를 순서대로 쌓은 기록.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MessageRecord {
    /// 추가 순서를 유지한 메시지 목록.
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

    /// AGENTS.md 읽기 표시를 시스템 메시지 끝에 한 줄로 더함.
    /// 표시가 없으면 기록을 바꾸지 않음.
    pub fn append_system_notice(&mut self, notice: &str) {
        let Some(system) = self
            .messages
            .iter_mut()
            .find(|message| message.role == Role::System)
        else {
            return;
        };
        system.content = format!("{}\n{notice}", system.content);
    }

    /// 어시스턴트 응답과 도구 호출 목록을 쌓음.
    pub fn push_assistant(&mut self, content: &str, tool_calls: &[RecordedToolCall]) {
        self.add(Role::Assistant, content, tool_calls);
    }

    /// 도구 결과를 `role: tool`과 정식 `tool_call_id`로 쌓음.
    /// 결과가 `read_file` 멀티모달 이미지 블록 JSON이면 `attachments`에 실어 모델에 전달.
    pub fn push_tool_result(&mut self, call: &RecordedToolCall, content: &str) {
        let id = call.id.as_deref().unwrap_or(call.name.as_str());
        let mut msg = RecordedMessage::tool_result(id, content);
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(content)
            && val.get("type").and_then(serde_json::Value::as_str) == Some("image_url")
            && val.get("image_url").is_some()
        {
            msg.content = "[image]".to_owned();
            msg.attachments = Some(serde_json::Value::Array(vec![val]));
        }
        self.messages.push(msg);
    }

    /// 글자 형식의 도구 결과·거부 글자를 `role: user` 글자로 쌓음. 호출 id는 두지 않음.
    pub fn push_text_tool_result(&mut self, content: &str) {
        self.add(Role::User, content, &[]);
    }

    /// 압축 결과로 기록을 통째로 바꿈. 전송 맥락 재조립용(저장본은 세션 파일이 정본).
    pub fn replace(&mut self, messages: Vec<RecordedMessage>) {
        self.messages = messages;
    }

    /// 메시지 하나를 추가 순서대로 넣음.
    pub(super) fn add(&mut self, role: Role, content: &str, tool_calls: &[RecordedToolCall]) {
        self.messages
            .push(RecordedMessage::new(role, content, tool_calls));
    }

    /// 첨부를 얹은 사용자 메시지 하나를 추가 순서대로 넣음. 첨부가 없으면 일반 메시지.
    pub(super) fn push_user(&mut self, content: &str, attachments: Option<serde_json::Value>) {
        let message = match attachments {
            Some(blocks) => RecordedMessage::with_attachments(Role::User, content, Some(blocks)),
            None => RecordedMessage::new(Role::User, content, &[]),
        };
        self.messages.push(message);
    }

    /// 기록을 요청 본문용 메시지로 옮김.
    pub fn chat_messages(&self) -> Vec<ChatMessage> {
        self.messages
            .iter()
            .map(RecordedMessage::chat_message)
            .collect()
    }
}
