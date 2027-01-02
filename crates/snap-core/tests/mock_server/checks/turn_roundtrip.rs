//! 턴 실실행 성공 경로 왕복 확인. 모의 서버가 실제로 응답하고
//! `run_and_store_turn`이 턴을 돌려받으며 세션 파일에 저장하기까지 한 왕복을 본다.
//! `TurnStoreFailed`는 저장 실패(디스크 쓰기 오류)를 시험에서 직접 만들 수 없어
//! 성공 왕복이 저장 경로가 열려 있음을 간접 근거로만 둔다(실패 분기는 라우트 거부 시험과 코드 표가 맡음).

use std::path::Path;
use std::path::PathBuf;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::server::session::turn_body_types::TurnRequestBody;
use snap_core::server::session::turn_run::TurnRunMaterials;
use snap_core::server::session::turn_run::run_and_store_turn;
use snap_core::server::stream::LiveBoard;
use snap_core::session::create_session_file;
use snap_core::session::resume_session;

use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;
use crate::usage_stream::chunks_with_usage;

/// 왕복 확인에 쓰는 세션 식별 값.
const SESSION_ID: &str = "sess-roundtrip";

/// 모의 서버 답이 턴으로 조립돼 세션 파일에 저장되고 이어 읽기까지 된다.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn run_and_store_turn_saves_answer_from_server() {
    let folder = TempFolder::create();
    let dir = folder.path();
    create_session_file(dir, SESSION_ID).expect("session file created");

    let server = MockServer::start().await.expect("mock server starts");
    server.enqueue(answer_script());

    let config = config_pointing_at(&server);
    let materials = TurnRunMaterials {
        config: &config,
        config_dir: dir,
        working_dir: dir,
        board: std::sync::Arc::new(LiveBoard::new()),
        approval: std::sync::Arc::new(snap_core::server::approval::ApprovalBoard::new()),
        interrupts: std::sync::Arc::new(snap_core::server::session::InterruptBoard::new()),
        queues: std::sync::Arc::new(snap_core::server::session::QueueBoard::new()),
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

    let turn = run_and_store_turn(&materials, SESSION_ID, &body)
        .await
        .expect("turn runs and saves");

    // 조립 필드 확인: 모의 서버가 준 답과 사용량이 턴 기록에 실림.
    assert_eq!(turn.index, 1, "first turn is numbered one");
    assert_eq!(turn.input, "과제", "prompt is stored as input");
    assert_eq!(turn.output, "가나", "server answer is stored as output");
    assert_eq!(turn.completion_tokens, 2, "usage token count is stored");
    assert_eq!(turn.model, "test-model", "config model is stored");
    assert!(
        !turn.tokens_estimated,
        "server usage means tokens are not estimated"
    );

    // 저장 확인: 세션을 이어 가하면 같은 턴이 돌아옴.
    let resumed = resume_session(dir, SESSION_ID).expect("session resumes");
    assert_eq!(resumed.turns.len(), 1, "one turn is saved");
    assert_eq!(
        resumed.turns[0].output, "가나",
        "saved turn keeps its answer"
    );

    // 요청 확인: 모의 서버가 채팅 요청 하나를 받았음.
    assert_eq!(server.requests().len(), 1, "one request reached the server");
    assert_eq!(
        server.requests().snapshot()[0].path,
        "/v1/chat/completions",
        "request goes to the chat path"
    );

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
