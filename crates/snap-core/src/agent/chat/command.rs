//! 슬래시 커맨드 해석. 사용자 입력 원문에서 커맨드 종류와 인자를 뽑음.
//! 실행(목록 조회·교체·전환)은 각각 `models`·`switch`·`session/address`가 맡고, 여기서는 해석만 함.

pub use crate::agent::chat::command_types::ClassifiedInput;
pub use crate::agent::chat::command_types::CommandKind;
pub use crate::agent::chat::command_types::SlashCommand;
use crate::consts::chat::COMMAND_PREFIX;
use crate::consts::chat::COMPACT_COMMAND;
use crate::consts::chat::HELP_COMMAND;
use crate::consts::chat::MODELS_COMMAND;
use crate::consts::chat::PLAN_COMMAND;
use crate::consts::chat::SESSION_COMMAND;
use crate::consts::chat::SESSIONS_COMMAND;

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
