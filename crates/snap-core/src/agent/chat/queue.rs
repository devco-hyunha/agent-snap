//! 응답 중 들어온 커맨드 큐. 순서대로 보관하고 턴이 끝난 뒤 꺼냄.
//! 보관·꺼내기만 맡고, 처리 방식 판정은 `dispatch`가 맡음.

use crate::agent::chat::command::SlashCommand;

/// 응답 중 대기한 커맨드 목록. 들어온 순서를 유지한다.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandQueue {
    /// 대기 중인 커맨드. 앞이 다음 실행 대상.
    pending: Vec<SlashCommand>,
}

impl CommandQueue {
    /// 빈 큐.
    pub const fn new() -> Self {
        Self {
            pending: Vec::new(),
        }
    }

    /// 큐에 커맨드 하나를 뒤에 붙임.
    pub fn push(&mut self, command: SlashCommand) {
        self.pending.push(command);
    }

    /// 맨 앞 커맨드를 꺼내서 넘김. 비어 있으면 없음.
    pub fn pop(&mut self) -> Option<SlashCommand> {
        if self.pending.is_empty() {
            return None;
        }
        Some(self.pending.remove(0))
    }

    /// 현재 대기 개수.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    /// 비어 있는지 확인.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// 대기 중인 커맨드 목록 읽기. 순서는 들어온 순서.
    #[must_use]
    pub fn pending(&self) -> &[SlashCommand] {
        &self.pending
    }
}
