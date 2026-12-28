//! `/help` 기본 슬래시 커맨드 안내 목록.

use crate::agent::chat::notice::CommandEntry;
use crate::consts::chat::COMPACT_COMMAND;
use crate::consts::chat::HELP_COMMAND;
use crate::consts::chat::MODELS_COMMAND;
use crate::consts::chat::PLAN_COMMAND;
use crate::consts::chat::SESSION_COMMAND;
use crate::consts::chat::SESSIONS_COMMAND;
use crate::locale::chat::CHAT_HELP_COMPACT;
use crate::locale::chat::CHAT_HELP_HELP;
use crate::locale::chat::CHAT_HELP_MODELS;
use crate::locale::chat::CHAT_HELP_PLAN;
use crate::locale::chat::CHAT_HELP_SESSION;
use crate::locale::chat::CHAT_HELP_SESSIONS;

/// `/help`에 표시할 기본 슬래시 커맨드 안내 목록.
#[must_use]
pub fn command_entries() -> Vec<CommandEntry> {
    vec![
        CommandEntry {
            name: MODELS_COMMAND.to_owned(),
            description: CHAT_HELP_MODELS.to_owned(),
        },
        CommandEntry {
            name: SESSIONS_COMMAND.to_owned(),
            description: CHAT_HELP_SESSIONS.to_owned(),
        },
        CommandEntry {
            name: SESSION_COMMAND.to_owned(),
            description: CHAT_HELP_SESSION.to_owned(),
        },
        CommandEntry {
            name: COMPACT_COMMAND.to_owned(),
            description: CHAT_HELP_COMPACT.to_owned(),
        },
        CommandEntry {
            name: PLAN_COMMAND.to_owned(),
            description: CHAT_HELP_PLAN.to_owned(),
        },
        CommandEntry {
            name: HELP_COMMAND.to_owned(),
            description: CHAT_HELP_HELP.to_owned(),
        },
    ]
}
