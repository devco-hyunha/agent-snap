//! 커맨드 실행 동작 조립. 해석된 커맨드를 기존 실행 창구에 이어 붙임.
//! 실행 본문 재구현 없음: 모델 교체는 `switch`, 목록은 `models`·`address`,
//! 압축 재료 조립은 `compact_material`, 창 한도·임계 계산은 `threshold`가 맡음.

use std::path::Path;

use crate::agent::chat::command::CommandKind;
use crate::agent::chat::command::SlashCommand;
use crate::agent::chat::compact_material::compact_notices_of;
use crate::agent::chat::discovery::discover_all;
use crate::agent::chat::listing_of;
use crate::config::SecretString;
use crate::config::types::Config;
use crate::config::types::HttpSettings;
use crate::session::address_session;
use crate::session::list_sessions;
use tokio_util::sync::CancellationToken;

/// 실행 결과. 성공한 동작이나 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    /// 모델 목록을 보여 주는 재료(설정 목록 + 조회 목록).
    ModelsListing(crate::agent::chat::ModelListing),

    /// 세션 목록을 보여 주는 재료(세션 ID 목록).
    SessionListing(Vec<String>),

    /// 세션 전환에 이어 간 세션 ID.
    SessionSwitched(String),

    /// `/compact` 압축 실행 결과. 알림 문구 목록을 함께 담음.
    Compacted(Vec<String>),

    /// 실행하지 않음(실행 지점이 아직 없거나 범위 밖).
    NotRun,

    /// 실행 실패 이유.
    Failed(RunFailure),
}

/// 실행 실패 이유. 값 대신 이유 종류만 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunFailure {
    /// 지금 쓸 수 없는 커맨드(실행 지점 미연결).
    NotAvailable,

    /// 세션 지목 실패(범위 밖 또는 없음).
    SessionAddress,
}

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
        // `/compact` 실행 연결(04-4 T2). 압축 파이프라인·재주입·가리기는 `compact_connect`가 맡음.
        // 대화형 루프가 없어 실행 재료는 인자로 받는다.
        CommandKind::Compact => RunOutcome::Compacted(compact_notices_of(
            command,
            config,
            key,
            project_dir,
            cancel,
        )),
        CommandKind::Help => RunOutcome::NotRun,
    }
}
