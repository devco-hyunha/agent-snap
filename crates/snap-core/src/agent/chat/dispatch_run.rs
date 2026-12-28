//! 커맨드 실행 동작 조립. 해석된 커맨드를 기존 실행 창구에 이어 붙임.
//! 실행 본문 재구현 없음. 모델 교체·목록·압축 재료·창 한도 계산은 각 정본 모듈이 맡음.

use std::path::Path;

use crate::agent::chat::command::CommandKind;
use crate::agent::chat::command::SlashCommand;
use crate::agent::chat::compact::material::compact_notices_of;
use crate::agent::chat::discovery::discover_all;
use crate::agent::chat::dispatch_entries::command_entries;
pub use crate::agent::chat::dispatch_types::RunFailure;
pub use crate::agent::chat::dispatch_types::RunOutcome;
use crate::agent::chat::listing_of;
use crate::agent::chat::notice::help_lines;
use crate::config::SecretString;
use crate::config::types::Config;
use crate::config::types::HttpSettings;
use crate::session::address_session;
use crate::session::list_sessions;
use tokio_util::sync::CancellationToken;

/// 커맨드 하나를 실행함. 모델 목록 조회는 네트워크를 타고, 그 외는 로컬만 씀.
pub async fn run_command(
    command: &SlashCommand,
    config: &Config,
    http: &HttpSettings,
    key: Option<&SecretString>,
    project_dir: &Path,
    cancel: &CancellationToken,
) -> RunOutcome {
    match command.kind {
        CommandKind::Models => {
            let discovered = discover_all(config, http, key, cancel).await;
            let ids: Vec<String> = discovered.into_iter().flat_map(|set| set.models).collect();
            RunOutcome::ModelsListing(listing_of(config, ids))
        }
        CommandKind::Sessions => RunOutcome::SessionListing(list_sessions(project_dir)),
        CommandKind::Session => match address_session(project_dir, &command.argument) {
            Ok(result) => RunOutcome::SessionSwitched(result.session_id),
            Err(_) => RunOutcome::Failed(RunFailure::SessionAddress),
        },
        // `/compact` 실행 연결. 압축 파이프라인·재주입·가리기는 `compact`의 `connect`·`material`이 맡음.
        // 대화형 루프가 없어 실행 재료는 인자로 받는다.
        CommandKind::Compact => RunOutcome::Compacted(compact_notices_of(
            command,
            config,
            key,
            project_dir,
            cancel,
        )),
        CommandKind::Help => RunOutcome::Help(help_lines(&command_entries())),
        CommandKind::Plan => RunOutcome::NotRun,
    }
}
