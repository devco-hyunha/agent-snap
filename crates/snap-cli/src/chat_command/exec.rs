//! 대화형 슬래시 커맨드 실행 배선. 세션 상태 반영·자격 증명 조회·코어 커맨드 호출을 맡음.

use std::path::Path;

use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::RunOutcome;
use snap_core::agent::chat::SlashCommand;
use snap_core::agent::chat::compact_notices_for_session;
use snap_core::agent::chat::run_command;
use snap_core::config::Config;
use snap_core::config::read_credentials;
use snap_core::config::resolve_api_key;
use tokio_util::sync::CancellationToken;

use super::super::chat_session::ChatSessionState;

/// 슬래시 커맨드 실행 결과 구분.
pub(super) enum ExecResult {
    /// 이미 표시 문구가 확정된 결과(모델 교체·세션 전환·계획 모드·압축).
    Lines(Vec<String>),
    /// 코어 `run_command` 실행 결과.
    Outcome(RunOutcome),
}

/// 커맨드 하나를 실행함. 세션 전환·모델 교체·계획 모드·압축은 세션 상태에 바로 반영.
pub(super) async fn execute_command(
    command: &SlashCommand,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    session: &mut ChatSessionState,
    cancel: &CancellationToken,
) -> ExecResult {
    if command.kind == CommandKind::Models && !command.argument.is_empty() {
        return match session.switch_model(config, &command.argument) {
            Ok(notices) => ExecResult::Lines(notices),
            Err(message) => ExecResult::Lines(vec![message]),
        };
    }
    if command.kind == CommandKind::Session {
        return match session.switch_session(working_dir, &command.argument) {
            Ok(id) | Err(id) => ExecResult::Lines(vec![id]),
        };
    }
    if command.kind == CommandKind::Plan {
        return match session.set_plan_mode(&command.argument) {
            Ok(notice) | Err(notice) => ExecResult::Lines(vec![notice]),
        };
    }
    if command.kind == CommandKind::Compact {
        let (next_turns, notices) = compact_notices_for_session(
            command,
            session.active_window,
            session.prior_turns.clone(),
            &mut session.compact_state,
            &mut session.constraint_registry,
        );
        session.prior_turns = next_turns;
        return ExecResult::Lines(notices);
    }
    let endpoint_name = config
        .endpoints
        .first()
        .map_or_else(String::new, |endpoint| endpoint.name.clone());
    let key = resolve_api_key(read_credentials(config_dir), &endpoint_name)
        .ok()
        .flatten();
    ExecResult::Outcome(
        run_command(
            command,
            config,
            &config.http,
            key.as_ref(),
            working_dir,
            cancel,
        )
        .await,
    )
}
