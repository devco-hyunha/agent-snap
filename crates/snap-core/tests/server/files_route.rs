//! 파일 조회 라우트 시험. 경로 가드 이탈 거부, 목록 읽기, 상한 자르기 단위와 Axum 왕복.

use std::io::Write;
use std::sync::Arc;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::files::contents::read_capped;
use snap_core::server::files::guard::resolve_project_path;
use snap_core::server::files::tree::list_entries;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::workspace;

const TOKEN: &str = "files-token";

/// 가드: 상위 디렉터리로 이탈하는 경로는 거부.
#[test]
fn guard_rejects_parent_escape() {
    let ws = workspace();
    assert!(resolve_project_path(ws.dir(), "../outside").is_none());
    assert!(resolve_project_path(ws.dir(), "a/../../outside").is_none());
}

/// 가드: 절대 경로는 거부.
#[test]
fn guard_rejects_absolute_path() {
    let ws = workspace();
    assert!(resolve_project_path(ws.dir(), "/etc/passwd").is_none());
}

/// 가드: 프로젝트 폴더 안의 상대 경로는 통과.
#[test]
fn guard_allows_relative_path() {
    let ws = workspace();
    assert!(resolve_project_path(ws.dir(), "src/main.rs").is_some());
}

/// 가드: 비밀 파일(.env 대소문자 변형·snap.jsonc·credentials.jsonc)과 .git은 차단.
#[test]
fn guard_blocks_secret_and_git_paths() {
    let ws = workspace();
    for blocked in [
        ".env",
        ".ENV",
        ".env.local",
        "sub/.ENV.prod",
        "snap.jsonc",
        "Snap.jsonc",
        "credentials.jsonc",
        "CREDENTIALS.JSONC",
        ".git",
        ".git/config",
        ".GIT/HEAD",
    ] {
        assert!(
            resolve_project_path(ws.dir(), blocked).is_none(),
            "expected blocked path: {blocked}"
        );
    }
}

/// 가드: 존재하는 파일은 canonicalize된 경로를 돌려줌.
#[test]
fn guard_returns_canonical_path_for_existing_file() {
    let ws = workspace();
    let file = ws.dir().join("hello.txt");
    std::fs::write(&file, "hi").expect("test writes file");
    let resolved = resolve_project_path(ws.dir(), "hello.txt").expect("allowed path");
    assert_eq!(resolved, file.canonicalize().expect("canonical path"));
}

/// 목록: 폴더가 먼저, 같은 종류끼리는 이름순으로 오름.
#[test]
fn tree_lists_dirs_first_then_names() {
    let ws = workspace();
    std::fs::create_dir(ws.dir().join("beta")).expect("test creates dir");
    std::fs::write(ws.dir().join("alpha.txt"), "a").expect("test writes file");

    let entries = list_entries(ws.dir());

    assert_eq!(entries.len(), 2);
    assert!(entries[0].is_dir);
    assert_eq!(entries[0].name, "beta");
    assert!(!entries[1].is_dir);
    assert_eq!(entries[1].name, "alpha.txt");
}

/// 내용: 상한을 넘는 파일은 잘라내고 잘라냈음을 알림.
#[test]
fn contents_truncates_over_limit() {
    let ws = workspace();
    let big_path = ws.dir().join("big.txt");
    let mut file = std::fs::File::create(&big_path).expect("test creates big file");
    file.write_all(&vec![b'x'; 600 * 1024])
        .expect("test writes big file");

    let contents = read_capped(&big_path).expect("test reads file");

    assert!(contents.truncated);
    assert_eq!(contents.text.len(), 512 * 1024);
}

/// 내용: 상한 안의 파일은 그대로 전달.
#[test]
fn contents_keeps_small_file() {
    let ws = workspace();
    let small_path = ws.dir().join("small.txt");
    std::fs::write(&small_path, "hello").expect("test writes file");

    let contents = read_capped(&small_path).expect("test reads file");

    assert!(!contents.truncated);
    assert_eq!(contents.text, "hello");
}

/// 왕복: 루트 조회가 200과 항목 목록으로 옴.
#[test]
fn files_route_lists_project_root() {
    let ws = workspace();
    std::fs::create_dir(ws.dir().join("src")).expect("test creates dir");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_get(&fixture.addr, "/files");

    assert_eq!(response.status, 200);
    let entries = response.body["entries"].as_array().expect("entries array");
    assert!(
        entries
            .iter()
            .any(|entry| entry["name"] == "src" && entry["is_dir"] == true)
    );
}

/// 왕복: 파일 조회가 200과 내용으로 옴.
#[test]
fn files_route_reads_file_content() {
    let ws = workspace();
    std::fs::write(ws.dir().join("note.txt"), "memorandum").expect("test writes file");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_get(&fixture.addr, "/files?path=note.txt");

    assert_eq!(response.status, 200);
    assert_eq!(response.body["content"], "memorandum");
    assert_eq!(response.body["truncated"], false);
}

/// 왕복: 상위 이탈 경로는 403으로 거부됨.
#[test]
fn files_route_rejects_path_escape() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_get(&fixture.addr, "/files?path=..");

    assert_eq!(response.status, 403);
}

/// 왕복: 토큰 없는 요청은 401.
#[test]
fn files_route_without_token_is_unauthorized() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    let response = send_status(&fixture.addr, "/files", Some(&bearer("Bearer wrong")));

    assert_eq!(response, 401);
}

/// GET 요청을 보내고 상태 코드와 본문을 받음.
#[allow(clippy::expect_used)]
fn send_get(addr: &str, path: &str) -> GetResponse {
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(format!("http://{addr}{path}"))
        .header("Authorization", bearer(TOKEN))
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

/// 인증 헤더 값.
fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}
