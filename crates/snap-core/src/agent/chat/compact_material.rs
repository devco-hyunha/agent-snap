//! /compact 실행 재료 조립. 커맨드 인자와 설정으로 창구 재료를 만들어 실행에 넘김.

use std::path::Path;

use crate::agent::MessageRecord;
use crate::agent::chat::command::SlashCommand;
use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact_run::CompactRequest;
use crate::agent::chat::compact_run::compact_result_notices;
use crate::agent::chat::compact_run::run_compact_command;
use crate::agent::chat::threshold::config_window;
use crate::agent::types::RecordedMessage;
use crate::config::SecretString;
use crate::config::types::Config;
use crate::session::RecordRedactor;
use tokio_util::sync::CancellationToken;

/// `/compact` 실행. 커맨드 인자와 설정으로 재료를 만들어 실행 조립을 부르고 알림 문구로 옮김.
pub(super) fn compact_notices_of(
    command: &SlashCommand,
    config: &Config,
    _key: Option<&SecretString>,
    _project_dir: &Path,
    _cancel: &CancellationToken,
) -> Vec<String> {
    // 실행 재료 기본값: 지시는 커맨드 인자, 요약을 타는 창은 실행마다 새로 잡음.
    let context_window = config_window(config);
    let instructions = match command.argument.is_empty() {
        true => None,
        false => Some(command.argument.as_str()),
    };
    let mut record = MessageRecord::new();
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let redactor = RecordRedactor::new();
    let summary_of = |_: &[RecordedMessage]| String::new();
    let mut request = CompactRequest {
        record: &mut record,
        context_window,
        state: &mut state,
        registry: &mut registry,
        redactor: &redactor,
        instructions,
        summarize: &summary_of,
    };
    let run = run_compact_command(&mut request);
    compact_result_notices(&run)
}
