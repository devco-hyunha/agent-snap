//! 슬래시 커맨드 해석. 사용자 입력 원문에서 커맨드 종류와 인자를 뽑음.
//! 실행(목록 조회·교체·전환)은 각각 `models`·`switch`·`session/address`가 맡고, 여기서는 해석만 함.

use crate::consts::chat::COMMAND_PREFIX;
use crate::consts::chat::COMPACT_COMMAND;
use crate::consts::chat::MODELS_COMMAND;
use crate::consts::chat::SESSION_COMMAND;
use crate::consts::chat::SESSIONS_COMMAND;

/// 해석된 슬래시 커맨드 하나. 종류와 남은 인자만 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashCommand {
    /// 커맨드 종류.
    pub kind: CommandKind,

    /// 커맨드 뒤 남은 인자 원문. 앞뒤 공백을 정리한 값. 없으면 빈 문자열.
    pub argument: String,
}

/// 슬래시 커맨드 종류. 이번 세부 작업은 네 개.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// `/models` — 모델 목록 표시.
    Models,

    /// `/sessions` — 세션 목록 표시.
    Sessions,

    /// `/session <id>` — 세션 전환.
    Session,

    /// `/compact [지시]` — 2단 압축 실행.
    Compact,
}

/// 사용자 입력을 슬래시 커맨드로 해석함.
/// 접두가 없거나 알 수 없는 커맨드이면 없음(사용자 입력으로 처리).
#[must_use]
pub fn parse_slash_command(input: &str) -> Option<SlashCommand> {
    let trimmed = input.trim();
    let body = trimmed.strip_prefix(COMMAND_PREFIX)?;
    let (name, argument) = body.split_once(' ').unwrap_or((body, ""));
    let kind = match name.trim() {
        MODELS_COMMAND => CommandKind::Models,
        SESSIONS_COMMAND => CommandKind::Sessions,
        SESSION_COMMAND => CommandKind::Session,
        COMPACT_COMMAND => CommandKind::Compact,
        _ => return None,
    };
    Some(SlashCommand {
        kind,
        argument: argument.trim().to_owned(),
    })
}
