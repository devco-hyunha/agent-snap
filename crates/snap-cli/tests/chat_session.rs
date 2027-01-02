//! 대화형 CLI 세션 상태와 슬래시 커맨드 실동작 시험.
#![allow(clippy::expect_used)]

#[path = "../src/chat_session/mod.rs"]
#[allow(dead_code)]
mod chat_session;

use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use chat_session::ChatSessionState;
use snap_core::agent::LoopAnswer;
use snap_core::agent::LoopOutcome;
use snap_core::agent::MessageRecord;
use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::RunOutcome;
use snap_core::agent::chat::SlashCommand;
use snap_core::agent::chat::compact_notices_for_session;
use snap_core::agent::chat::run_command;
use snap_core::config::Config;
use snap_core::config::config_from_str;
use tokio_util::sync::CancellationToken;

/// 시험별 고유 임시 폴더 가드. 종료 시 정리함.
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("snap-cli-test-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn test_config() -> Config {
    config_from_str(
        r#"{
            "endpoints": [{
                "name": "local",
                "base_url": "http://127.0.0.1:1/v1",
                "kind": "openai",
                "models": [
                    { "name": "big", "id": "big-id", "context_window": 4096 },
                    { "name": "small", "id": "small-id", "context_window": 256 }
                ]
            }]
        }"#,
        Path::new("test.jsonc"),
    )
    .expect("config parses")
}

fn answered(text: &str) -> LoopOutcome {
    LoopOutcome::Answered(LoopAnswer {
        content: text.to_owned(),
        record: MessageRecord::new(),
        fallback: None,
        switches: Vec::new(),
        finish_reason: Some("stop".to_owned()),
        tokens_predicted: Some(12),
        cached_tokens: None,
    })
}

#[test]
fn session_persists_turns_and_resumes_multi_turn_history() {
    let temp = TempDir::new("persist");
    let config = test_config();
    let mut session =
        ChatSessionState::open(temp.path(), None, None, &config).expect("new session");
    let id = session.session_id.clone();
    session
        .record_turn(temp.path(), &answered("첫 응답"), "첫 질문", &config)
        .expect("record turn");

    let resumed =
        ChatSessionState::open(temp.path(), Some(&id), None, &config).expect("resume session");
    assert_eq!(resumed.session_id, id);
    assert_eq!(
        resumed.prior_turns,
        vec![("첫 질문".to_owned(), "첫 응답".to_owned())]
    );
}

#[test]
fn session_switches_between_saved_sessions_and_models() {
    let temp = TempDir::new("switch");
    let config = test_config();
    let mut first = ChatSessionState::open(temp.path(), None, None, &config).expect("first");
    let first_id = first.session_id.clone();
    first
        .record_turn(temp.path(), &answered("응답 1"), "질문 1", &config)
        .expect("save first");
    let second = ChatSessionState::open(temp.path(), None, None, &config).expect("second");
    let second_id = second.session_id;

    first
        .switch_session(temp.path(), &second_id)
        .expect("switch to second");
    assert_eq!(first.session_id, second_id);
    assert!(first.prior_turns.is_empty());

    first
        .switch_session(temp.path(), &first_id)
        .expect("switch back");
    assert_eq!(first.prior_turns.len(), 1);

    let notices = first
        .switch_model(&config, "local/small")
        .expect("switch model");
    assert!(!notices.is_empty());
    assert_eq!(first.active_model.as_deref(), Some("local/small"));
    assert_eq!(first.active_window, 256);
    assert!(first.switch_model(&config, "local/missing").is_err());
}

#[test]
fn compact_command_runs_on_real_session_history() {
    let temp = TempDir::new("compact");
    let config = test_config();
    let mut session = ChatSessionState::open(temp.path(), None, None, &config).expect("session");
    session.prior_turns = vec![
        ("목표 설명".to_owned(), "가나다라마바사".repeat(120)),
        ("금지 사항 유지".to_owned(), "아자차카타파하".repeat(120)),
    ];
    let command = SlashCommand {
        kind: CommandKind::Compact,
        argument: "핵심만 유지".to_owned(),
    };
    let (next_turns, notices) = compact_notices_for_session(
        &command,
        200,
        session.prior_turns.clone(),
        &mut session.compact_state,
        &mut session.constraint_registry,
    );
    assert!(!notices.is_empty());
    assert!(!next_turns.is_empty());
    assert!(next_turns.len() <= session.prior_turns.len());
}

#[tokio::test]
async fn help_command_returns_help_lines() {
    let temp = TempDir::new("help");
    let config = test_config();
    let command = SlashCommand {
        kind: CommandKind::Help,
        argument: String::new(),
    };
    let outcome = run_command(
        &command,
        &config,
        &config.http,
        None,
        temp.path(),
        &CancellationToken::new(),
    )
    .await;
    match outcome {
        RunOutcome::Help(lines) => {
            assert!(lines.len() >= 7, "title + 6 commands: {lines:?}");
        }
        other => panic!("expected Help outcome, got {other:?}"),
    }
}

#[test]
fn plan_command_toggles_and_sets_session_plan_mode() {
    let temp = TempDir::new("plan");
    let config = test_config();
    let mut session = ChatSessionState::open(temp.path(), None, None, &config).expect("session");
    assert_eq!(
        session.plan_mode,
        snap_core::consts::plan_mode::PlanMode::Off
    );
    assert!(session.set_plan_mode("").is_ok());
    assert_eq!(
        session.plan_mode,
        snap_core::consts::plan_mode::PlanMode::On
    );
    assert!(session.set_plan_mode("off").is_ok());
    assert_eq!(
        session.plan_mode,
        snap_core::consts::plan_mode::PlanMode::Off
    );
    assert!(session.set_plan_mode("on").is_ok());
    assert_eq!(
        session.plan_mode,
        snap_core::consts::plan_mode::PlanMode::On
    );
    assert!(session.set_plan_mode("invalid").is_err());
}
