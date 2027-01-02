//! T2 백엔드 통합 시험: 지정 턴 되감기, 체크포인트 Diff 미리보기, 영속 승인 패턴 조회/삭제·차단 목록.

use std::sync::Arc;
use std::time::Duration;

use snap_core::consts::guard::BLOCKED_FILE_NAMES;
use snap_core::consts::rules::APPROVAL_PATTERNS_FILE_NAME;
use snap_core::server::approval::ApprovalBoard;
use snap_core::session::append_turn;
use snap_core::session::resume_session;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite_with_config_dir;
use crate::materials::loopback_settings;
use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "t2-route-token";

/// `APPROVAL_PATTERNS_FILE_NAME`이 파일 도구 차단 목록에 포함돼 있는지 확인.
#[test]
fn approval_patterns_file_is_in_blocked_file_names() {
    assert!(BLOCKED_FILE_NAMES.contains(&APPROVAL_PATTERNS_FILE_NAME));
}

/// `turn_index` 지정 체크포인트 복원 시 해당 턴부터 끝까지 원자 되감기 확인.
#[test]
fn checkpoint_restore_rewinds_to_specified_turn_index() {
    let ws = workspace();
    append_turn(ws.dir(), "s1", &turn(1, "첫 질문", "첫 답")).expect("t1");
    append_turn(ws.dir(), "s1", &turn(2, "둘째 질문", "둘째 답")).expect("t2");
    append_turn(ws.dir(), "s1", &turn(3, "셋째 질문", "셋째 답")).expect("t3");

    let cfg_dir = workspace();
    let fixture = ignite_with_config_dir(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        cfg_dir.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (status, body) = send_req(
        &fixture.addr,
        "POST",
        "/sessions/s1/checkpoint/restore",
        Some(r#"{"restore_code":false,"restore_conversation":true,"turn_index":2}"#),
    );
    assert_eq!(status, 200);
    let parsed: serde_json::Value = serde_json::from_str(&body).expect("json");
    assert_eq!(parsed["conversation_restored"], true);
    assert_eq!(parsed["restored_prompt"], "둘째 질문");

    let resumed = resume_session(ws.dir(), "s1").expect("resume");
    assert_eq!(resumed.turns.len(), 1);
    assert_eq!(resumed.turns[0].input, "첫 질문");
}

/// 체크포인트 Diff 미리보기 라우트가 유효 턴에서 200, 범위 밖에서 404 반환 확인.
#[test]
fn checkpoint_diff_route_returns_200_or_404() {
    let ws = workspace();
    append_turn(ws.dir(), "s2", &turn(1, "질문", "답")).expect("t1");
    let cfg_dir = workspace();
    let fixture = ignite_with_config_dir(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        cfg_dir.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (ok_status, _) = send_req(
        &fixture.addr,
        "GET",
        "/sessions/s2/checkpoints/1/diff",
        None,
    );
    assert_eq!(ok_status, 200);

    let (miss_status, _) = send_req(
        &fixture.addr,
        "GET",
        "/sessions/s2/checkpoints/9/diff",
        None,
    );
    assert_eq!(miss_status, 404);
}

/// 승인 패턴 조회·삭제 라우트 동작 확인.
#[test]
fn approval_patterns_list_and_delete() {
    let ws = workspace();
    let legacy_dir = ws.dir().join(".snap");
    std::fs::create_dir_all(&legacy_dir).expect("mkdir");
    std::fs::write(
        legacy_dir.join(APPROVAL_PATTERNS_FILE_NAME),
        r#"["cargo test", "npm run lint"]"#,
    )
    .expect("write patterns");

    let cfg_dir = workspace();
    let fixture = ignite_with_config_dir(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        cfg_dir.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (status, body) = send_req(&fixture.addr, "GET", "/approval/patterns", None);
    assert_eq!(status, 200);
    let list: serde_json::Value = serde_json::from_str(&body).expect("json");
    assert_eq!(list["patterns"].as_array().map(Vec::len), Some(2));

    let (del_status, del_body) = send_req(&fixture.addr, "DELETE", "/approval/patterns/0", None);
    assert_eq!(del_status, 200);
    let after: serde_json::Value = serde_json::from_str(&del_body).expect("json");
    assert_eq!(after["patterns"].as_array().map(Vec::len), Some(1));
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
