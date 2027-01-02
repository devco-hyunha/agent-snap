//! 턴 실실행이 실시간 자리에 남기는 이벤트 확인. 모의 서버 응답을 실제로 흘려보내
//! 델타와 세션 종료가 순서대로 쌓이는지 본다.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::audit::AuditRecorder;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::QueueBoard;
use snap_core::server::session::live_wiring::LiveTurnWiring;
use snap_core::server::session::live_wiring::subscribe_approval;
use snap_core::server::session::turn_body_types::TurnRequestBody;
use snap_core::server::session::turn_run::TurnRunMaterials;
use snap_core::server::session::turn_run::run_and_store_turn;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::LiveEvent;
use snap_core::session::RecordRedactor;
use snap_core::session::create_session_file;

use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;
use crate::usage_stream::chunks_with_usage;

/// 확인에 쓰는 세션 식별 값.
const SESSION_ID: &str = "sess-live-events";

/// 턴을 실제로 돌리면 델타 두 조각과 세션 종료가 순서대로 쌓인다.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn turn_run_pushes_deltas_then_session_end() {
    let folder = TempFolder::create();
    let dir = folder.path();
    create_session_file(dir, SESSION_ID).expect("session file created");

    let server = MockServer::start().await.expect("mock server starts");
    server.enqueue(answer_script());

    let board = Arc::new(LiveBoard::new());
    let materials = TurnRunMaterials {
        config: &config_pointing_at(&server),
        config_dir: dir,
        working_dir: dir,
        board: Arc::clone(&board),
        approval: Arc::new(ApprovalBoard::new()),
        interrupts: Arc::new(InterruptBoard::new()),
        queues: Arc::new(QueueBoard::new()),
    };
    let body = TurnRequestBody {
        prompt: "과제".to_owned(),
        model: None,
        attachments: Vec::new(),
        plan_mode: None,
        client_id: None,
        context_files: Vec::new(),
        context_items: Vec::new(),
    };

    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("turn runs and saves");

    let events = board.snapshot(SESSION_ID);
    let names: Vec<&LiveEvent> = events.iter().collect();
    let texts: Vec<String> = names
        .iter()
        .filter_map(|event| match event {
            LiveEvent::AssistantText { text } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        vec!["가".to_owned(), "나".to_owned()],
        "server deltas arrive in order"
    );
    assert_eq!(
        events.last(),
        Some(&LiveEvent::SessionEnd),
        "session end is the last event"
    );

    server.stop();
}

/// 다른 세션에 쌓인 이벤트는 섞이지 않는다.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn turn_run_keeps_events_of_its_own_session() {
    let folder = TempFolder::create();
    let dir = folder.path();
    create_session_file(dir, SESSION_ID).expect("session file created");

    let server = MockServer::start().await.expect("mock server starts");
    server.enqueue(answer_script());

    let board = Arc::new(LiveBoard::new());
    let materials = TurnRunMaterials {
        config: &config_pointing_at(&server),
        config_dir: dir,
        working_dir: dir,
        board: Arc::clone(&board),
        approval: Arc::new(ApprovalBoard::new()),
        interrupts: Arc::new(InterruptBoard::new()),
        queues: Arc::new(QueueBoard::new()),
    };
    let body = TurnRequestBody {
        prompt: "과제".to_owned(),
        model: None,
        attachments: Vec::new(),
        plan_mode: None,
        client_id: None,
        context_files: Vec::new(),
        context_items: Vec::new(),
    };

    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("turn runs and saves");

    let other = board.snapshot("sess-other");
    assert!(
        other.is_empty(),
        "another session keeps no events from this turn"
    );

    server.stop();
}

/// 대기 목록에 확인 요청이 올라가면 실시간 자리에 `approval_request`가 쌓인다.
#[test]
fn approval_notice_reaches_live_board() {
    let folder = TempFolder::create();
    let board = Arc::new(LiveBoard::new());
    let approval = Arc::new(ApprovalBoard::new());
    let audit = Arc::new(AuditRecorder::new(
        folder.path(),
        SESSION_ID,
        Arc::new(RecordRedactor::new()),
    ));
    let wiring = LiveTurnWiring {
        board: &board,
        approval: &approval,
        audit: &audit,
    };

    let subscriber = subscribe_approval(&wiring, SESSION_ID);
    let key = approval
        .try_register(SESSION_ID, "명령 실행 확인", Duration::from_secs(60))
        .expect("register succeeds");

    let events = board.snapshot(SESSION_ID);
    assert_eq!(
        events,
        vec![LiveEvent::ApprovalRequest {
            key,
            description: "명령 실행 확인".to_owned(),
        }],
        "a registered request shows up as one approval_request event"
    );
    drop(subscriber);
}

/// 도구를 부르는 왕복이 있으면 도구 호출과 도구 결과가 순서대로 쌓인다.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn turn_run_pushes_tool_call_then_tool_result() {
    let folder = TempFolder::create();
    let dir = folder.path();
    create_session_file(dir, SESSION_ID).expect("session file created");

    let server = MockServer::start().await.expect("mock server starts");
    // 첫 왕복은 도구 호출, 두 번째 왕복은 최종 답.
    server.enqueue(tool_call_script());
    server.enqueue(answer_script());

    let board = Arc::new(LiveBoard::new());
    let materials = TurnRunMaterials {
        config: &config_pointing_at(&server),
        config_dir: dir,
        working_dir: dir,
        board: Arc::clone(&board),
        approval: Arc::new(ApprovalBoard::new()),
        interrupts: Arc::new(InterruptBoard::new()),
        queues: Arc::new(QueueBoard::new()),
    };
    let body = TurnRequestBody {
        prompt: "과제".to_owned(),
        model: None,
        attachments: Vec::new(),
        plan_mode: None,
        client_id: None,
        context_files: Vec::new(),
        context_items: Vec::new(),
    };

    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("turn runs and saves");

    let names = board
        .snapshot(SESSION_ID)
        .iter()
        .map(snap_core::server::stream::name_of)
        .collect::<Vec<&str>>();
    assert!(
        names.contains(&"tool_call"),
        "tool call event is pushed: {names:?}"
    );
    assert!(
        names.contains(&"tool_result"),
        "tool result event is pushed after the tool runs: {names:?}"
    );
    let call_at = names.iter().position(|name| *name == "tool_call");
    let result_at = names.iter().position(|name| *name == "tool_result");
    let Some(call_at) = call_at else {
        return;
    };
    let Some(result_at) = result_at else {
        return;
    };
    assert!(
        call_at < result_at,
        "tool result comes after the tool call: {names:?}"
    );
    assert_eq!(
        names.last(),
        Some(&"session_end"),
        "session end is the last event: {names:?}"
    );

    server.stop();
}

/// 턴을 실제로 돌리면 도구 호출이 감사 기록 파일에 남는다.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn turn_run_writes_tool_calls_to_the_audit_file() {
    let folder = TempFolder::create();
    let dir = folder.path();
    create_session_file(dir, SESSION_ID).expect("session file created");

    let server = MockServer::start().await.expect("mock server starts");
    // 첫 왕복은 도구 호출, 두 번째 왕복은 최종 답.
    server.enqueue(tool_call_script());
    server.enqueue(answer_script());

    let board = Arc::new(LiveBoard::new());
    let materials = TurnRunMaterials {
        config: &config_pointing_at(&server),
        config_dir: dir,
        working_dir: dir,
        board: Arc::clone(&board),
        approval: Arc::new(ApprovalBoard::new()),
        interrupts: Arc::new(InterruptBoard::new()),
        queues: Arc::new(QueueBoard::new()),
    };
    let body = TurnRequestBody {
        prompt: "과제".to_owned(),
        model: None,
        attachments: Vec::new(),
        plan_mode: None,
        client_id: None,
        context_files: Vec::new(),
        context_items: Vec::new(),
    };

    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("turn runs and saves");

    let path = snap_core::server::audit::store::audit_file_in(dir, SESSION_ID);
    let text = std::fs::read_to_string(&path).expect("audit file is written");
    let lines: Vec<serde_json::Value> = text
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).expect("audit line is json"))
        .collect();

    assert!(
        !lines.is_empty(),
        "tool activity leaves audit lines behind: {text}"
    );
    assert!(
        lines.iter().all(|line| line["kind"] == "tool"),
        "every audit line names its kind: {lines:?}"
    );
    // 세션 로그 파일은 그대로 남아야 함(감사 파일이 세션 파일을 덮지 않음).
    let session = snap_core::session::session_file_in(dir, SESSION_ID);
    assert!(session.exists(), "the session file stays intact");

    server.stop();
}

/// 임시 작업 폴더. 값을 들고 있으면 드롭 때 지워짐.
struct TempFolder {
    /// 임시 폴더 값.
    _temp: tempfile::TempDir,

    /// 폴더 경로.
    dir: PathBuf,
}

impl TempFolder {
    /// 임시 작업 폴더를 만듦.
    #[allow(clippy::expect_used)]
    fn create() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let dir = temp.path().to_path_buf();
        Self { _temp: temp, dir }
    }

    /// 폴더 경로.
    fn path(&self) -> &Path {
        &self.dir
    }
}

/// 문장 조각과 사용량 종료 조각을 응답 스크립트로 만듦.
fn answer_script() -> MockScript {
    let steps: Vec<StreamStep> = chunks_with_usage()
        .into_iter()
        .map(|line| StreamStep::chunk(line.into_bytes()))
        .collect();
    MockScript::ok().with_body(steps)
}

/// 도구 호출 한 개와 도구 결과가 올 수 있게 하는 첫 왕복 응답 스크립트.
/// 두 번째 왕복에서 최종 답을 받게 하려면 호출부가 답 스크립트를 함께 넣음.
fn tool_call_script() -> MockScript {
    let delta = serde_json::json!({
        "tool_calls": [{
            "index": 0,
            "id": "call-1",
            "function": { "name": "list_dir", "arguments": "{\"path\":\".\"}" }
        }]
    });
    let payload = serde_json::json!({ "choices": [{ "delta": delta }] }).to_string();
    let stop = serde_json::json!({
        "choices": [{ "delta": {}, "finish_reason": "tool_calls" }]
    })
    .to_string();
    let steps: Vec<StreamStep> = vec![
        StreamStep::chunk(format!("data: {payload}\n\n").into_bytes()),
        StreamStep::chunk(format!("data: {stop}\n\n").into_bytes()),
        StreamStep::chunk(b"data: [DONE]\n\n".to_vec()),
    ];
    MockScript::ok().with_body(steps)
}

/// 모의 서버 주소를 가리키는 설정을 해석함.
#[allow(clippy::expect_used)]
fn config_pointing_at(server: &MockServer) -> Config {
    let text = format!(
        r#"{{
            "endpoints": [{{
                "name": "mock",
                "base_url": "{}",
                "kind": "openai",
                "models": [{{ "name": "test-model", "id": "test-model" }}]
            }}]
        }}"#,
        server.base_url()
    );
    config_from_str(&text, Path::new("test-snap.jsonc")).expect("test config parses")
}
