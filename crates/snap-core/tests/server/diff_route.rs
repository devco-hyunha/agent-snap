//! diff 라우트 시험. hunk 묶기 단위, 코멘트 보관소, Axum 왕복과 인증 거부를 확인한다.

use std::sync::Arc;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::diff::board::CommentBoard;
use snap_core::server::diff::collect::file_diff;
use snap_core::server::diff::types::DiffLineKind;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::workspace;

const TOKEN: &str = "diff-token";

/// hunk: 바뀐 줄 위아래 문맥 3줄이 함께 싣인다.
#[test]
fn file_diff_keeps_context_lines() {
    let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\nm\nn\no\n";
    let new = "a\nb\nc\nd\ne\nf\ng\nX\ni\nj\nk\nl\nm\nn\no\n";

    let view = file_diff("t.txt", old, new);

    assert_eq!(view.hunks.len(), 1);
    let hunk = &view.hunks[0];
    let deleted = hunk
        .lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Deleted)
        .count();
    let added = hunk
        .lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Added)
        .count();
    let context = hunk
        .lines
        .iter()
        .filter(|l| l.kind == DiffLineKind::Context)
        .count();
    assert_eq!((deleted, added, context), (1, 1, 6));
}

/// hunk: 먼 곳의 두 변경은 서로 분리된 hunk가 된다.
#[test]
fn file_diff_splits_far_apart_changes() {
    let old: String = (1..=30).map(|n| format!("line{n}\n")).collect();
    let new: String = old
        .lines()
        .enumerate()
        .map(|(i, l)| if i == 1 || i == 28 { "changed" } else { l })
        .collect::<Vec<_>>()
        .join("\n");

    let view = file_diff("t.txt", &old, &format!("{new}\n"));

    assert_eq!(view.hunks.len(), 2);
}

/// 보관소: 세션별로 코멘트가 나뉘어 조회된다.
#[test]
fn board_lists_comments_per_session() {
    let board = CommentBoard::new();
    board.add(comment("s1", "a.txt", 3, "첫째"));
    board.add(comment("s2", "b.txt", 7, "둘째"));

    assert_eq!(board.list_of("s1").len(), 1);
    assert_eq!(board.list_of("s2")[0].text, "둘째");
    assert!(board.list_of("s3").is_empty());
}

/// 왕복: diff 조회가 200과 files 배열로 옴.
#[test]
fn diff_route_returns_file_list() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_get(&fixture.addr, "/diff");

    assert_eq!(response.status, 200);
    assert!(response.body["files"].is_array());
}

/// 왕복: 코멘트 등록 후 조회하면 세션별 목록으로 돌아온다.
#[test]
fn comments_route_roundtrip() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let post = send_post(
        &fixture.addr,
        "/comments",
        r#"{"session_id":"s1","file":"a.txt","line":2,"text":"확인 필요"}"#,
    );
    assert_eq!(post.status, 200);

    let response = send_get(&fixture.addr, "/comments?session_id=s1");
    assert_eq!(response.status, 200);
    let comments = response.body["comments"]
        .as_array()
        .expect("comments array");
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0]["text"], "확인 필요");
}

/// 왕복: 빈 본문의 코멘트 등록은 400으로 거부된다.
#[test]
fn comments_route_rejects_empty_body() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let post = send_post(
        &fixture.addr,
        "/comments",
        r#"{"session_id":"","file":"","line":1,"text":""}"#,
    );

    assert_eq!(post.status, 400);
}

/// 왕복: 토큰 없는 diff 요청은 401.
#[test]
fn diff_route_without_token_is_unauthorized() {
    let ws = workspace();
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_status(&fixture.addr, "/diff", Some("Bearer wrong"));

    assert_eq!(response, 401);
}

/// 코멘트 한 건 재료.
fn comment(
    session_id: &str,
    file: &str,
    line: u32,
    text: &str,
) -> snap_core::server::diff::types::CommentView {
    snap_core::server::diff::types::CommentView {
        session_id: session_id.to_owned(),
        file: file.to_owned(),
        line,
        text: text.to_owned(),
    }
}

/// GET 요청을 보내고 상태 코드와 본문을 받음.
#[allow(clippy::expect_used)]
fn send_get(addr: &str, path: &str) -> GetResponse {
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(format!("http://{addr}{path}"))
        .header("Authorization", format!("Bearer {TOKEN}"))
        .send()
        .expect("send request");
    let status = response.status().as_u16();
    let text = response.text().expect("read response");
    GetResponse {
        status,
        body: serde_json::from_str(&text).unwrap_or_default(),
    }
}

/// POST 요청을 보내고 상태 코드와 본문을 받음.
#[allow(clippy::expect_used)]
fn send_post(addr: &str, path: &str, body: &str) -> GetResponse {
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(format!("http://{addr}{path}"))
        .header("Authorization", format!("Bearer {TOKEN}"))
        .body(body.to_owned())
        .send()
        .expect("send request");
    let status = response.status().as_u16();
    let text = response.text().expect("read response");
    GetResponse {
        status,
        body: serde_json::from_str(&text).unwrap_or_default(),
    }
}

/// GET 요청의 상태 코드만.
#[allow(clippy::expect_used)]
fn send_status(addr: &str, path: &str, token: Option<&str>) -> u16 {
    let client = reqwest::blocking::Client::new();
    let mut request = client.get(format!("http://{addr}{path}"));
    if let Some(token) = token {
        request = request.header("Authorization", token);
    }
    let response = request.send().expect("send request");
    response.status().as_u16()
}

/// GET 응답. 상태 코드와 본문 json.
struct GetResponse {
    /// HTTP 상태 코드.
    status: u16,

    /// 본문 json.
    body: serde_json::Value,
}
