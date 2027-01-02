//! T4 백엔드 통합 시험: 설정 조회 키 마스킹(원문 비노출)·API 키 원자 저장/삭제·규칙 조회/저장.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite_with_config_dir;
use crate::materials::loopback_settings;
use crate::workspace::workspace;

const TOKEN: &str = "t4-route-token";

/// `PUT /settings/keys/{endpoint}` 저장 후 `GET /settings/config` 응답에 키 원문이 노출되지 않음.
#[test]
fn settings_keys_never_leak_raw_secret_in_config_response() {
    let ws = workspace();
    let cfg_dir = workspace();
    let fixture = ignite_with_config_dir(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        cfg_dir.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (st_put, _) = send_req(
        &fixture.addr,
        "PUT",
        "/settings/keys/demo-ep",
        Some(r#"{"key":"sk-super-secret-value-9876"}"#),
    );
    assert_eq!(st_put, 200);

    let (st_cfg, body_cfg) = send_req(&fixture.addr, "GET", "/settings/config", None);
    assert_eq!(st_cfg, 200);
    assert!(
        !body_cfg.contains("sk-super-secret-value-9876"),
        "raw API key must never appear in GET /settings/config"
    );

    let (st_del, _) = send_req(&fixture.addr, "DELETE", "/settings/keys/demo-ep", None);
    assert_eq!(st_del, 200);
}

/// 프로젝트 규칙(`AGENTS.md`·`.snap/rules/*.md`) 조회·저장 및 비허용 경로 차단 확인.
#[test]
fn settings_rules_list_save_and_reject_outside_path() {
    let ws = workspace();
    let cfg_dir = workspace();
    let fixture = ignite_with_config_dir(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        cfg_dir.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let (st_save, _) = send_req(
        &fixture.addr,
        "POST",
        "/settings/rules",
        Some(r##"{"path":"AGENTS.md","content":"# 프로젝트 규칙\n"}"##),
    );
    assert_eq!(st_save, 200);

    let (st_list, body_list) = send_req(&fixture.addr, "GET", "/settings/rules", None);
    assert_eq!(st_list, 200);
    assert!(body_list.contains("# 프로젝트 규칙"));

    let (st_bad, _) = send_req(
        &fixture.addr,
        "POST",
        "/settings/rules",
        Some(r#"{"path":".env","content":"SECRET=1"}"#),
    );
    assert_eq!(st_bad, 403);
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
            "PUT" => client.put(url),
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
