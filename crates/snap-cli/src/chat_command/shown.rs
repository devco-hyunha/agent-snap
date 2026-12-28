//! 커맨드 실행 표시. 이미 읽은 슬래시 한 줄을 큐까지 이어서 돌리고 결과를 출력함.

use std::path::Path;

use snap_core::agent::chat::ClassifiedInput;
use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::RunOutcome;
use snap_core::agent::chat::SlashCommand;
use snap_core::agent::chat::classify_input;
use snap_core::agent::chat::failed_text;
use snap_core::agent::chat::interactive::candidates;
use snap_core::agent::chat::unknown_command_text;
use snap_core::config::Config;
use tokio_util::sync::CancellationToken;

use super::super::chat_session::ChatSessionState;
use super::exec::ExecResult;
use super::exec::execute_command;

/// 슬래시 한 줄 처리: 이미 읽은 줄을 해석해 실행하고 대기 큐도 이어서 돌림.
pub async fn handle_slash(
    line: &str,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    session: &mut ChatSessionState,
    cancel: &CancellationToken,
) {
    match classify_input(line) {
        ClassifiedInput::Command(command) => {
            run_shown(&command, config, config_dir, working_dir, session, cancel).await;
            while let Some(queued) = state.queue.pop() {
                run_shown(&queued, config, config_dir, working_dir, session, cancel).await;
            }
        }
        ClassifiedInput::Unknown { name } => {
            println!("{}", unknown_command_text(&name, &candidates()));
        }
        ClassifiedInput::UserText => {}
    }
}

/// 커맨드 하나를 실행하고 결과 종류별로 보여 줌.
pub async fn run_shown(
    command: &SlashCommand,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    session: &mut ChatSessionState,
    cancel: &CancellationToken,
) {
    match execute_command(command, config, config_dir, working_dir, session, cancel).await {
        ExecResult::Lines(lines) => print_lines(&lines),
        ExecResult::Outcome(outcome) => print_outcome(outcome),
    }
}

/// 한 줄에서 코어 해석 부품으로 커맨드를 하나 뽑음. 커맨드가 아니면 없음.
pub fn parse_command_of(line: &str) -> Option<SlashCommand> {
    match classify_input(line) {
        ClassifiedInput::Command(command) => Some(command),
        _ => None,
    }
}

/// 코어 커맨드 실행 결과를 종류별로 출력함.
fn print_outcome(outcome: RunOutcome) {
    match outcome {
        RunOutcome::ModelsListing(listing) => {
            for entry in &listing.configured {
                println!("{} / {}", entry.endpoint, entry.name);
            }
            print_lines(&listing.discovered);
        }
        RunOutcome::SessionListing(ids) => print_lines(&ids),
        RunOutcome::SessionSwitched(id) => println!("{id}"),
        RunOutcome::Compacted(notices) | RunOutcome::Help(notices) => print_lines(&notices),
        RunOutcome::NotRun => {}
        RunOutcome::Failed(_) => println!("{}", failed_text("")),
    }
}

/// 문자열 목록을 한 줄씩 출력함.
fn print_lines(lines: &[String]) {
    for line in lines {
        println!("{line}");
    }
}
