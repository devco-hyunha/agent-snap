//! 서버 턴 실행의 델타 감시·자동 교정 배선 확인.
//! `detect-only`·`detect-and-correct`·`enabled=false` 세 모드가 스트림·감사·재요청까지 올바르게 잇는지 본다.

use std::path::Path;
use std::sync::Arc;

use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::session::InterruptBoard;
use snap_core::server::session::QueueBoard;
use snap_core::server::session::turn_body_types::TurnRequestBody;
use snap_core::server::session::turn_run::TurnRunMaterials;
use snap_core::server::session::turn_run::run_and_store_turn;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::LiveEvent;
use snap_core::session::create_session_file;
use snap_core::session::session_dir_in;

use crate::script::MockScript;
use crate::script::StreamStep;
use crate::server::MockServer;

/// 확인에 쓰는 세션 식별 값.
const SESSION_ID: &str = "sess-monitor-wire";

/// 감지만 모드에서 감지가 스트림과 감사 파일에 남고 재요청은 일어나지 않음.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn detect_only_broadcasts_and_audits_without_reissue() {
    let temp = tempfile::tempdir().expect("temp dir");
    let dir = temp.path();
    create_session_file(dir, SESSION_ID).expect("session created");
    let server = MockServer::start().await.expect("mock server starts");
    server.enqueue(mixed_language_script());

    let board = Arc::new(LiveBoard::new());
    let config = monitor_config(&server, true, "detect-only");
    run_one_turn(&config, dir, Arc::clone(&board)).await;

    let events = board.snapshot(SESSION_ID);
    let detected_pos = events.iter().position(
        |e| matches!(e, LiveEvent::MonitorDetected { category, .. } if category == "language-mix"),
    );
    let end_pos = events
        .iter()
        .position(|e| matches!(e, LiveEvent::SessionEnd));
    assert!(
        detected_pos.is_some(),
        "monitor_detected event is emitted: {events:?}"
    );
    assert!(
        detected_pos < end_pos,
        "detection precedes session_end: {events:?}"
    );
    let audit = read_audit_states(dir);
    assert!(
        audit.contains(&"language-mix".to_owned()),
        "audit records detection: {audit:?}"
    );
    assert!(
        !audit.contains(&"corrected".to_owned()),
        "detect-only does not correct: {audit:?}"
    );
    assert_eq!(server.requests().len(), 1, "detect-only does not reissue");
}

/// 자동 교정 모드에서 감지가 스트림·감사에 남고 재요청까지 발동됨.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn detect_and_correct_broadcasts_audits_and_reissues() {
    let temp = tempfile::tempdir().expect("temp dir");
    let dir = temp.path();
    create_session_file(dir, SESSION_ID).expect("session created");
    let server = MockServer::start().await.expect("mock server starts");
    server.enqueue(mixed_language_script());
    server.enqueue(clean_script());

    let board = Arc::new(LiveBoard::new());
    let config = monitor_config(&server, true, "detect-and-correct");
    run_one_turn(&config, dir, Arc::clone(&board)).await;

    let events = board.snapshot(SESSION_ID);
    assert!(
        events.iter().any(|e| matches!(e, LiveEvent::MonitorDetected { category, .. } if category == "language-mix")),
        "monitor_detected event is emitted: {events:?}"
    );
    let audit = read_audit_states(dir);
    assert!(
        audit.contains(&"language-mix".to_owned()),
        "audit records detection: {audit:?}"
    );
    assert!(
        audit.contains(&"corrected".to_owned()),
        "audit records correction: {audit:?}"
    );
    assert_eq!(
        server.requests().len(),
        2,
        "correction triggers reissue request"
    );
}

/// 감시 꺼짐에서는 감지 이벤트·감사 상태·재요청이 모두 생략됨.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn monitor_off_skips_detection_and_audit() {
    let temp = tempfile::tempdir().expect("temp dir");
    let dir = temp.path();
    create_session_file(dir, SESSION_ID).expect("session created");
    let server = MockServer::start().await.expect("mock server starts");
    server.enqueue(mixed_language_script());

    let board = Arc::new(LiveBoard::new());
    let config = monitor_config(&server, false, "detect-and-correct");
    run_one_turn(&config, dir, Arc::clone(&board)).await;

    let events = board.snapshot(SESSION_ID);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, LiveEvent::MonitorDetected { .. }))
    );
    assert!(
        read_audit_states(dir).is_empty(),
        "audit has no monitor states when off"
    );
    assert_eq!(server.requests().len(), 1, "monitor off does not reissue");
}

/// 공통 턴 한 번 실행.
#[allow(clippy::expect_used)]
async fn run_one_turn(config: &Config, dir: &Path, board: Arc<LiveBoard>) {
    let materials = TurnRunMaterials {
        config,
        config_dir: dir,
        working_dir: dir,
        board,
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
        .expect("turn runs and stores");
}

/// 언어 혼합 조각을 흘리는 응답 스크립트.
fn mixed_language_script() -> MockScript {
    text_script("안녕하세요 漢字로 답합니다")
}

/// 정상 한국어 응답 스크립트.
fn clean_script() -> MockScript {
    text_script("안녕하세요 한국어로 답합니다")
}

/// 한 조각 본문과 종료 표식을 담는 SSE 스크립트.
fn text_script(text: &str) -> MockScript {
    let delta = serde_json::json!({ "choices": [{ "delta": { "content": text } }] });
    let done = serde_json::json!({ "choices": [{ "delta": {}, "finish_reason": "stop" }] });
    MockScript::ok().with_body(vec![
        StreamStep::chunk(format!("data: {delta}\n\n").into_bytes()),
        StreamStep::chunk(format!("data: {done}\n\n").into_bytes()),
        StreamStep::chunk(b"data: [DONE]\n\n".to_vec()),
    ])
}

/// 감시 설정을 넣은 모의 서버 설정을 만듦.
#[allow(clippy::expect_used)]
fn monitor_config(server: &MockServer, enabled: bool, mode: &str) -> Config {
    let text = format!(
        r#"{{
            "endpoints": [{{
                "name": "mock",
                "base_url": "{}",
                "kind": "openai",
                "models": [{{ "name": "test-model", "id": "test-model" }}]
            }}],
            "monitor": {{
                "enabled": {enabled},
                "mode": "{mode}"
            }}
        }}"#,
        server.base_url()
    );
    config_from_str(&text, Path::new("test-snap.jsonc")).expect("config parses")
}

/// 감사 파일의 `state` 행 이름 목록을 읽음.
fn read_audit_states(dir: &Path) -> Vec<String> {
    let path = session_dir_in(dir).join(format!("{SESSION_ID}.audit.jsonl"));
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter_map(|row| row.get("state")?.as_str().map(ToOwned::to_owned))
        .collect()
}
