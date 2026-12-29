//! 대화형 루프 입력 판정. 한 줄 입력을 커맨드 판정에 넘기고, 종료 입력을 가름.
//! 종료 커맨드는 슬래시 커맨드 해석과 별개로 이 파일만 맡음.

pub use super::types::InputVerdict;
use crate::consts::interactive_exit::EXIT_COMMAND;
use crate::consts::interactive_exit::EXIT_COMMAND_PREFIX;
use crate::consts::interactive_exit::QUIT_COMMAND;

/// 한 줄 입력을 판정함. 먼저 종료 커맨드와 빈 줄을 가르고, 접두가 있으면 슬래시 판정.
#[must_use]
pub fn classify_line(input: &str) -> InputVerdict {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return InputVerdict::End;
    }
    if let Some(body) = trimmed.strip_prefix(EXIT_COMMAND_PREFIX)
        && (body.trim() == EXIT_COMMAND || body.trim() == QUIT_COMMAND)
    {
        return InputVerdict::End;
    }
    match trimmed.strip_prefix(EXIT_COMMAND_PREFIX) {
        Some(_) => InputVerdict::Slash,
        None => InputVerdict::UserText,
    }
}
