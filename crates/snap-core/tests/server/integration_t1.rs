//! 멀티 워크스페이스 등록·전환·허용 목록 밖 경로 거부 통합 시험.

use std::fs;
use std::sync::Arc;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::listener::routes::ActiveTurnGuard;
use tempfile::TempDir;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;

#[test]
fn workspace_register_switch_and_reject_outside() {
    let dir_a = TempDir::new().expect("temp dir a");
    let dir_b = TempDir::new().expect("temp dir b");
    let dir_unregistered = TempDir::new().expect("temp dir c");
    fs::write(dir_b.path().join("hello.txt"), "world").expect("seed file");

    let settings = loopback_settings(free_port());
    let token = fixed_token("t1-tok");
    let board = Arc::new(ApprovalBoard::new());
    let fixture = ignite(&settings, &token, None, dir_a.path(), &board);
    let client = reqwest::blocking::Client::new();
    let base = format!("http://{}", fixture.addr);

    // 미등록 경로 전환은 403 거부.
    let res = client
        .post(format!("{base}/workspace"))
        .header("Authorization", "Bearer t1-tok")
        .body(serde_json::json!({ "root": dir_unregistered.path() }).to_string())
        .send()
        .expect("switch unregistered");
    assert_eq!(res.status().as_u16(), 403);

    // 존재하지 않는 경로 등록은 400 거부.
    let res = client
        .post(format!("{base}/workspace/register"))
        .header("Authorization", "Bearer t1-tok")
        .body(serde_json::json!({ "root": dir_a.path().join("missing-sub") }).to_string())
        .send()
        .expect("register missing");
    assert_eq!(res.status().as_u16(), 400);

    // dir_b 등록 후 전환 성공 및 allowed 목록 2건 확인.
    let res = client
        .post(format!("{base}/workspace/register"))
        .header("Authorization", "Bearer t1-tok")
        .body(serde_json::json!({ "root": dir_b.path() }).to_string())
        .send()
        .expect("register dir_b");
    assert_eq!(res.status().as_u16(), 200);
    let body: serde_json::Value = res.json().expect("json");
    assert_eq!(body["allowed"].as_array().map(Vec::len), Some(2));

    // 활성 턴이 실행 중일 때는 워크스페이스 전환을 409로 차단.
    {
        let _active = ActiveTurnGuard::try_acquire("t1-active-turn").expect("active turn guard");
        let res = client
            .post(format!("{base}/workspace"))
            .header("Authorization", "Bearer t1-tok")
            .body(serde_json::json!({ "root": dir_b.path() }).to_string())
            .send()
            .expect("switch blocked while active");
        assert_eq!(res.status().as_u16(), 409);
    }

    let res = client
        .post(format!("{base}/workspace"))
        .header("Authorization", "Bearer t1-tok")
        .body(serde_json::json!({ "root": dir_b.path() }).to_string())
        .send()
        .expect("switch dir_b");
    assert_eq!(res.status().as_u16(), 200);

    // 전환 후 /files 조회가 dir_b의 hello.txt를 반환하는지 확인.
    let res = client
        .get(format!("{base}/files"))
        .header("Authorization", "Bearer t1-tok")
        .send()
        .expect("files in dir_b");
    assert_eq!(res.status().as_u16(), 200);
    let text = res.text().expect("text");
    assert!(text.contains("hello.txt"));
}
