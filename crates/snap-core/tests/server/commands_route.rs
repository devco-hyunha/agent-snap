//! 커스텀 슬래시 명령 라우트(`GET /commands`) 통합 시험.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::workspace;

const TOKEN: &str = "commands-route-token";

/// 인증 헤더 없으면 401 반환.
#[test]
fn commands_route_rejects_missing_token() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );
    let (status, _) = get_commands(&fixture.addr, false);
    assert_eq!(status, 401);
}

/// 프로젝트 `.snap/commands/*.md` 파일 수집 및 요약 추출 확인.
#[test]
fn commands_route_loads_project_markdown_commands() {
    let ws = workspace();
    let cmd_dir = ws.dir().join(".snap").join("commands");
    std::fs::create_dir_all(&cmd_dir).expect("create commands dir");
    std::fs::write(
        cmd_dir.join("review.md"),
        "# 코드 리뷰\n\n변경된 파일을 리뷰해 주세요.\n",
    )
    .expect("write review command");
    std::fs::write(cmd_dir.join("ignored.txt"), "not markdown").expect("write txt");

    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );
    let (status, body) = get_commands(&fixture.addr, true);
    assert_eq!(status, 200);
    let parsed: serde_json::Value = serde_json::from_str(&body).expect("valid json");
    let list = parsed["commands"].as_array().expect("commands array");
    assert!(
        list.iter().any(|item| {
            item["command"] == "/review"
                && item["description"] == "코드 리뷰"
                && item["source"] == "project"
        }),
        "project review command should be listed: {body}"
    );
    assert!(
        !list.iter().any(|item| item["command"] == "/ignored"),
        "non-markdown file must be ignored"
    );
}

#[allow(clippy::expect_used)]
fn get_commands(addr: &str, with_auth: bool) -> (u16, String) {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("client");
        let mut req = client.get(format!("http://{addr}/commands"));
        if with_auth {
            req = req.header("authorization", format!("Bearer {TOKEN}"));
        }
        let res = req.send().await.expect("send");
        let status = res.status().as_u16();
        let body = res.text().await.unwrap_or_default();
        (status, body)
    })
}
