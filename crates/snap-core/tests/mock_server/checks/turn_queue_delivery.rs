//! 중간 지시 큐의 턴 끝 전달 확인. 실행 중 쌓인 지시가 다음 턴 요청 본문에
//! 앞부터 실려 가는지를 모의 서버 요청 기록으로 본다.

use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::QueueBoard;
use snap_core::server::session::queue_board::PushError;
use snap_core::server::session::turn_body_types::TurnRequestBody;
use snap_core::server::session::turn_run::TurnRunMaterials;
use snap_core::server::session::turn_run::run_and_store_turn;
use snap_core::server::stream::LiveBoard;
use snap_core::session::create_session_file;

use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;
use crate::usage_stream::chunks_with_usage;

/// 확인에 쓰는 세션 식별 값.
const SESSION_ID: &str = "sess-queue-delivery";

/// 큐 깊이 한도 시험에 쓰는 값.
const DEPTH: usize = 5;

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

/// 턴이 도는 동안 쌓인 지시는 다음 턴 요청에 앞부터 실려 간다.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn queued_messages_reach_the_next_turn_prompt() {
    let folder = TempFolder::create();
    let dir = folder.path();
    create_session_file(dir, SESSION_ID).expect("session file created");

    let server = MockServer::start().await.expect("mock server starts");
    // 세 턴의 응답을 순서대로 내보냄.
    server.enqueue(answer_script());
    server.enqueue(answer_script());
    server.enqueue(answer_script());

    let queues = Arc::new(QueueBoard::new());
    let materials = TurnRunMaterials {
        config: &config_pointing_at(&server),
        config_dir: dir,
        working_dir: dir,
        board: Arc::new(LiveBoard::new()),
        approval: Arc::new(ApprovalBoard::new()),
        interrupts: Arc::new(InterruptBoard::new()),
        queues: Arc::clone(&queues),
    };
    let body = TurnRequestBody {
        prompt: "첫 과제".to_owned(),
        model: None,
        attachments: Vec::new(),
        plan_mode: None,
        client_id: None,
        context_files: Vec::new(),
        context_items: Vec::new(),
    };

    // 첫 턴은 큐가 비어 있는 상태로 돌림.
    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("first turn runs");

    // 첫 턴이 도는 동안 중간 지시가 쌓인 상황을 큐에 넣고 다음 턴을 돌림.
    queues
        .push(SESSION_ID, "중간 지시 첫째", DEPTH)
        .expect("first queue push");
    queues
        .push(SESSION_ID, "중간 지시 둘째", DEPTH)
        .expect("second queue push");
    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("second turn runs");

    let requests = server.requests().snapshot();
    assert!(
        requests.len() >= 2,
        "두 턴이 요청을 보냄: {}",
        requests.len()
    );
    let second = &requests[1].body_text();
    assert!(
        second.contains("중간 지시 첫째"),
        "first queued message reaches the next turn: {second}"
    );
    assert!(
        second.contains("중간 지시 둘째"),
        "second queued message reaches the next turn: {second}"
    );
    let first_at = second
        .find("중간 지시 첫째")
        .expect("first queued message present");
    let second_at = second
        .find("중간 지시 둘째")
        .expect("second queued message present");
    assert!(
        first_at < second_at,
        "queued messages keep their order: {second}"
    );
    assert!(
        second.contains("첫 과제"),
        "original prompt still reaches the next turn: {second}"
    );
    // 첫 턴에는 중간 지시가 실리지 않음(큐가 비어 있던 때 돌린 턴).
    let first = &requests[0].body_text();
    assert!(
        !first.contains("중간 지시"),
        "queued messages do not leak into an earlier turn: {first}"
    );
    // 세 번째 턴: 큐가 비어 있어서 원본 과제만 감.
    run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("third turn runs");
    let third = &server.requests().snapshot()[2].body_text();
    assert!(
        !third.contains("중간 지시"),
        "queue is empty after delivery: {third}"
    );

    server.stop();
}

/// 큐가 가득 찼을 때 새 지시는 거부되고 기존 지시는 그대로 남는다.
#[test]
fn full_queue_refuses_new_message_and_keeps_its_own() {
    let queues = QueueBoard::new();
    for index in 0..DEPTH {
        queues
            .push(SESSION_ID, &format!("지시 {index}"), DEPTH)
            .expect("push within depth");
    }

    let outcome = queues.push(SESSION_ID, "한도 초과", DEPTH);

    assert_eq!(outcome, Err(PushError::Full), "한도를 넘으면 거부");
    assert_eq!(queues.depth_of(SESSION_ID), DEPTH, "기존 지시는 그대로");
    let drained = queues.drain(SESSION_ID);
    assert_eq!(
        drained.first().map(String::as_str),
        Some("지시 0"),
        "가져 갈 때도 앞부터 나감"
    );
}
