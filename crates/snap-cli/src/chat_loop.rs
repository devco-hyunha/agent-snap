//! 대화형 입력 순환. 한 줄을 읽고 바쁜 상태·슬래시·턴 실행을 분기함.

use std::path::Path;

use snap_core::agent::chat::BusyStep;
use snap_core::agent::chat::InputVerdict;
use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::busy_step;
use snap_core::agent::chat::classify_line;
use snap_core::config::Config;
use snap_core::locale::interactive::CHAT_INPUT_PROMPT;
use snap_core::run::AsyncRuleApprover;
use tokio_util::sync::CancellationToken;

use super::chat_approver::TerminalApprover;
use super::chat_command::input::read_line;
use super::chat_command::shown::handle_slash;
use super::chat_command::shown::parse_command_of;
use super::chat_command::shown::run_shown;
use super::chat_session::ChatSessionState;
use super::chat_turn::turn::assemble::run_user_turn;

/// 종료 판정(`InputVerdict::End`)이 날 때까지 한 줄씩 돌리는 순환.
pub(super) async fn loop_until_end(
    parsed: &super::chat_args::ChatArgs,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    session: &mut ChatSessionState,
) {
    let cancel = CancellationToken::new();
    let Ok(rules) = snap_core::tools::load_rules(config_dir) else {
        return;
    };
    let terminal_approver = TerminalApprover::new();
    let rule_approver = AsyncRuleApprover::new(&rules, &terminal_approver);
    loop {
        print!("{CHAT_INPUT_PROMPT}");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        let Some(line) = read_line() else {
            break;
        };
        match classify_line(&line) {
            InputVerdict::End => break,
            InputVerdict::UserText => match busy_step(state, &line) {
                BusyStep::Nothing => {
                    state.busy = true;
                    run_user_turn(
                        &line,
                        parsed,
                        config,
                        config_dir,
                        working_dir,
                        state,
                        session,
                        &rule_approver,
                    )
                    .await;
                    state.busy = false;
                }
                BusyStep::RunNow(command, notice) => {
                    println!("{notice}");
                    run_shown(&command, config, config_dir, working_dir, session, &cancel).await;
                }
                BusyStep::Queued(_count, notice) => {
                    if let Some(command) = parse_command_of(&line) {
                        state.queue.push(command);
                    }
                    println!("{notice}");
                }
                BusyStep::Typo(notice) => println!("{notice}"),
            },
            InputVerdict::Slash => {
                handle_slash(
                    &line,
                    config,
                    config_dir,
                    working_dir,
                    state,
                    session,
                    &cancel,
                )
                .await;
            }
        }
    }
}
