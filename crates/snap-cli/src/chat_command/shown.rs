//! 커맨드 실행 표시. 슬래시 한 줄을 실행하고 결과 종류별로 보여 줌.

use std::path::Path;

use snap_core::agent::chat::ClassifiedInput;
use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::RunOutcome;
use snap_core::agent::chat::SlashCommand;
use snap_core::agent::chat::classify_input;
use snap_core::agent::chat::failed_text;
use snap_core::agent::chat::interactive::candidates;
use snap_core::agent::chat::run_command;
use snap_core::agent::chat::unknown_command_text;
use snap_core::config::Config;
use snap_core::config::resolve_api_key;

use super::input::read_line;

/// 슬래시 한 줄 처리: 코어 커맨드 실행 부품에 이어 붙이고 결과를 보여 줌.
/// 실행이 끝나면 대기 큐를 비우며 돌림(큐 보관은 코어 정본).
pub async fn handle_slash(
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    state: &mut LoopState,
    cancel: &tokio_util::sync::CancellationToken,
) {
    let line = read_line().unwrap_or_default();
    match classify_input(&line) {
        ClassifiedInput::Command(command) => {
            run_shown(&command, config, config_dir, working_dir, cancel).await;
            // 대기 큐에 쌓인 커맨드도 이어서 돌림.
            while let Some(command) = state.queue.pop() {
                run_shown(&command, config, config_dir, working_dir, cancel).await;
            }
        }
        ClassifiedInput::Unknown { name } => {
            println!("{}", unknown_command_text(&name, &candidates()));
        }
        ClassifiedInput::UserText => {}
    }
}

/// 커맨드 하나를 실행하고 결과 종류별로 보여 줌. 실행 본문은 코어 정본이 맡음.
pub async fn run_shown(
    command: &SlashCommand,
    config: &Config,
    config_dir: &Path,
    working_dir: &Path,
    cancel: &tokio_util::sync::CancellationToken,
) {
    // 키는 자격 파일에 있을 때만 읽음. 값은 어디에도 내지 않음.
    let endpoint_name = config
        .endpoints
        .first()
        .map_or_else(String::new, |endpoint| endpoint.name.clone());
    let key = resolve_api_key(
        snap_core::config::read_credentials(config_dir),
        &endpoint_name,
    )
    .ok()
    .flatten();
    // 코어 커맨드 실행 부품에 이어 붙임(로직 복사 없음).
    match run_command(
        command,
        config,
        &config.http,
        key.as_ref(),
        working_dir,
        cancel,
    )
    .await
    {
        RunOutcome::ModelsListing(listing) => {
            for entry in &listing.configured {
                println!("{} / {}", entry.endpoint, entry.name);
            }
            for model in &listing.discovered {
                println!("{model}");
            }
        }
        RunOutcome::SessionListing(ids) => {
            for id in &ids {
                println!("{id}");
            }
        }
        RunOutcome::SessionSwitched(id) => println!("{id}"),
        RunOutcome::Compacted(notices) => {
            for notice in &notices {
                println!("{notice}");
            }
        }
        RunOutcome::NotRun => {}
        RunOutcome::Failed(_) => println!("{}", failed_text("")),
    }
}

/// 한 줄에서 코어 해석 부품으로 커맨드를 하나 뽑음. 커맨드가 아니면 없음.
pub fn parse_command_of(line: &str) -> Option<SlashCommand> {
    match classify_input(line) {
        ClassifiedInput::Command(command) => Some(command),
        _ => None,
    }
}
