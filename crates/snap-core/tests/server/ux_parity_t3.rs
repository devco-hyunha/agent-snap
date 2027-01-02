//! T3 백엔드 통합 시험: 파일 쓰기(`mtime` 충돌·`.env` 차단)·CRUD·전역 grep·Git 스테이징/커밋.

use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::workspace;

const TOKEN: &str = "t3-route-token";

/// 파일 쓰기·`mtime` 충돌(409)·`.env` 차단(403)·CRUD·전역 grep 통합 확인.
#[test]
fn file_ops_write_conflict_block_crud_and_search() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (st_env, _) = send_req(
        &fixture.addr,
        "POST",
        "/files/write",
        Some(r#"{"path":".env","content":"SECRET=1"}"#),
    );
    assert_eq!(st_env, 403);

    let (st_create, _) = send_req(
        &fixture.addr,
        "POST",
        "/files/create",
        Some(r#"{"path":"hello.txt","is_dir":false}"#),
    );
    assert_eq!(st_create, 200);

    let (st_write, body_write) = send_req(
        &fixture.addr,
        "POST",
        "/files/write",
        Some(r#"{"path":"hello.txt","content":"alpha\nbeta needle\n"}"#),
    );
    assert_eq!(st_write, 200);
    let written: serde_json::Value = serde_json::from_str(&body_write).expect("json");
    let mtime = written["mtime_ms"].as_u64().expect("mtime");

    let (st_conflict, _) = send_req(
        &fixture.addr,
        "POST",
        "/files/write",
        Some(&format!(
            r#"{{"path":"hello.txt","content":"new","expected_mtime_ms":{}}}"#,
            mtime.saturating_sub(5000)
        )),
    );
    assert_eq!(st_conflict, 409);

    let (st_search, body_search) = send_req(&fixture.addr, "GET", "/files/search?q=needle", None);
    assert_eq!(st_search, 200);
    let found: serde_json::Value = serde_json::from_str(&body_search).expect("json");
    assert_eq!(found["matches"][0]["path"], "hello.txt");
    assert_eq!(found["matches"][0]["line"], 2);

    let (st_rename, _) = send_req(
        &fixture.addr,
        "POST",
        "/files/rename",
        Some(r#"{"from":"hello.txt","to":"renamed.txt"}"#),
    );
    assert_eq!(st_rename, 200);

    let (st_del, _) = send_req(&fixture.addr, "DELETE", "/files?path=renamed.txt", None);
    assert_eq!(st_del, 200);
}

/// 변경(Diff) 탭 Git 스테이징·로컬 커밋 라우트 확인.
#[test]
fn diff_git_stage_and_commit_in_temp_repo() {
    let ws = workspace();
    let run = |args: &[&str]| {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(ws.dir())
                .status()
                .expect("git")
                .success()
        );
    };
    run(&["init", "-q"]);
    run(&["config", "user.name", "Test"]);
    run(&["config", "user.email", "test@example.com"]);
    std::fs::write(ws.dir().join("a.txt"), "v1\n").expect("write");

    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (st_stage, _) = send_req(
        &fixture.addr,
        "POST",
        "/diff/stage",
        Some(r#"{"path":"a.txt"}"#),
    );
    assert_eq!(st_stage, 200);

    let (st_commit, _) = send_req(
        &fixture.addr,
        "POST",
        "/diff/commit",
        Some(r#"{"message":"initial commit"}"#),
    );
    assert_eq!(st_commit, 200);

    let (st_mismatch, _) = send_req(
        &fixture.addr,
        "POST",
        "/diff/revert-hunk",
        Some(r#"{"path":"a.txt","patch":"--- a/.env\n+++ b/.env\n@@ -1 +1 @@\n-x\n+y\n"}"#),
    );
    assert_eq!(st_mismatch, 403);
}

#[allow(clippy::expect_used)]
fn send_req(addr: &str, method: &str, path: &str, body: Option<&str>) -> (u16, String) {
    let rt = tokio::runtime::Runtime::new().expect("rt");
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("client");
        let url = format!("http://{addr}{path}");
        let mut req = match method {
            "POST" => client.post(url),
            "DELETE" => client.delete(url),
            _ => client.get(url),
        };
        req = req.header("authorization", format!("Bearer {TOKEN}"));
        if let Some(payload) = body {
            req = req
                .header("content-type", "application/json")
                .body(payload.to_owned());
        }
        let res = req.send().await.expect("send");
        let status = res.status().as_u16();
        let text = res.text().await.unwrap_or_default();
        (status, text)
    })
}
