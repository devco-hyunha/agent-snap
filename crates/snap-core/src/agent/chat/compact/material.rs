//! /compact 실행 재료 조립. 커맨드 인자와 설정으로 창구 재료를 만들어 실행에 넘김.

use std::path::Path;

use crate::agent::chat::command::SlashCommand;
use crate::agent::chat::compact::attempts::AttemptState;
use crate::agent::chat::compact::constraints::ConstraintRegistry;
use crate::agent::chat::compact::history::compact_session_turns;
use crate::agent::chat::threshold::config_window;
use crate::config::SecretString;
use crate::config::types::Config;
use crate::session::list_sessions;
use crate::session::resume_session;
use tokio_util::sync::CancellationToken;

/// `/compact` 실행. 프로젝트의 최근 세션 대화를 읽어 정본 압축 파이프라인을 돌리고 알림 문구를 돌려줌.
pub fn compact_notices_of(
    command: &SlashCommand,
    config: &Config,
    _key: Option<&SecretString>,
    project_dir: &Path,
    _cancel: &CancellationToken,
) -> Vec<String> {
    let prior_turns = latest_session_turns(project_dir);
    let mut state = AttemptState::new();
    let mut registry = ConstraintRegistry::new();
    let window = config_window(config);
    let (_turns, notices) =
        compact_notices_for_session(command, window, prior_turns, &mut state, &mut registry);
    notices
}

/// 지정한 세션의 실제 대화 이력을 압축하고 교체할 이력과 알림 문구를 함께 돌려줌.
pub fn compact_notices_for_session(
    command: &SlashCommand,
    context_window: u64,
    prior_turns: Vec<(String, String)>,
    state: &mut AttemptState,
    registry: &mut ConstraintRegistry,
) -> (Vec<(String, String)>, Vec<String>) {
    let instructions = (!command.argument.is_empty()).then_some(command.argument.as_str());
    compact_session_turns(
        prior_turns,
        context_window,
        context_window,
        state,
        registry,
        instructions,
    )
}

/// 프로젝트 폴더에서 가장 최근 세션 파일의 대화 이력을 읽음. 없으면 빈 목록.
fn latest_session_turns(project_dir: &Path) -> Vec<(String, String)> {
    let Some(last_id) = list_sessions(project_dir).into_iter().last() else {
        return Vec::new();
    };
    resume_session(project_dir, &last_id)
        .map(|resumed| {
            resumed
                .turns
                .into_iter()
                .map(|turn| (turn.input, turn.output))
                .collect()
        })
        .unwrap_or_default()
}
