//! 슬래시 커맨드 해석. 사용자 입력 원문에서 커맨드 종류와 인자를 뽑음.
//! 실행(목록 조회·교체·전환)은 각각 `models`·`switch`·`session/address`가 맡고, 여기서는 해석만 함.

use crate::consts::chat::COMMAND_PREFIX;
use crate::consts::chat::COMPACT_COMMAND;
use crate::consts::chat::HELP_COMMAND;
use crate::consts::chat::MODELS_COMMAND;
use crate::consts::chat::PLAN_COMMAND;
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

/// 슬래시 커맨드 종류. 인식하는 이름마다 하나씩 둔다.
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

    /// `/help` — 커맨드 목록 표시.
    Help,

    /// `/plan [on|off]` — 계획 모드 전환.
    Plan,
}

/// 입력 해석 판정. 일반 입력·커맨드·오타를 한곳에서 가른다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassifiedInput {
    /// 커맨드가 아닌 일반 사용자 입력(접두 없음).
    UserText,

    /// 해석된 커맨드.
    Command(SlashCommand),

    /// 접두는 있지만 이름을 못 찾음(오타). 쓴 이름만 담음.
    Unknown {
        /// 사용자가 쓴 커맨드 이름.
        name: String,
    },
}

/// 사용자 입력을 커맨드로 해석함. 접두가 없으면 일반 입력, 이름을 못 찾으면 오타.
#[must_use]
pub fn classify_input(input: &str) -> ClassifiedInput {
    let trimmed = input.trim();
    let Some(body) = trimmed.strip_prefix(COMMAND_PREFIX) else {
        return ClassifiedInput::UserText;
    };
    let (name, argument) = body.split_once(' ').unwrap_or((body, ""));
    let name = name.trim();
    if name.is_empty() {
        return ClassifiedInput::UserText;
    }
    match kind_of(name) {
        Some(kind) => ClassifiedInput::Command(SlashCommand {
            kind,
            argument: argument.trim().to_owned(),
        }),
        None => ClassifiedInput::Unknown {
            name: name.to_owned(),
        },
    }
}

/// 사용자 입력을 슬래시 커맨드로 해석함.
/// 접두가 없거나 알 수 없는 커맨드이면 없음(사용자 입력으로 처리).
#[must_use]
pub fn parse_slash_command(input: &str) -> Option<SlashCommand> {
    match classify_input(input) {
        ClassifiedInput::Command(command) => Some(command),
        ClassifiedInput::UserText | ClassifiedInput::Unknown { .. } => None,
    }
}

/// 이름 하나로 커맨드 종류를 찾음. 목록에 없으면 없음.
fn kind_of(name: &str) -> Option<CommandKind> {
    match name {
        MODELS_COMMAND => Some(CommandKind::Models),
        SESSIONS_COMMAND => Some(CommandKind::Sessions),
        SESSION_COMMAND => Some(CommandKind::Session),
        COMPACT_COMMAND => Some(CommandKind::Compact),
        HELP_COMMAND => Some(CommandKind::Help),
        PLAN_COMMAND => Some(CommandKind::Plan),
        _ => None,
    }
}
