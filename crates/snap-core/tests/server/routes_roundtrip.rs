//! 라우트 5종 Axum 왕복 시험. 점화한 서버에 HTTP 요청을 보내고
//! 상태 코드·본문·SSE 서식을 확인. 신호 변환 정본 함수는 복사하지 않음.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;
use snap_core::session::append_turn;

use crate::materials::fixed_token;
use crate::materials::free_port;
use crate::materials::ignite;
use crate::materials::loopback_settings;
use crate::workspace::turn;
use crate::workspace::workspace;

const TOKEN: &str = "route-token";

/// 지목 라우트: 세션 ID가 있으면 200.
#[test]
fn session_route_answers_with_state() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let status = get_status(&fixture.addr, "/session/sess-1");

    assert_eq!(status, 200);
}

/// 지목 라우트: 없는 세션 ID는 404.
#[test]
fn session_route_of_missing_session_is_not_found() {
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &Arc::new(ApprovalBoard::new()),
    );

    let status = get_status(&fixture.addr, "/session/no-such");

    assert_eq!(status, 404);
}

/// 이어 가기 라우트: 저장한 턴이 본문으로 되돌아옴.
#[test]
fn continue_route_returns_stored_turns() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );
    let body = format!(r#"{{ "project": "{}" }}"#, project_path(ws.dir()));

    let response = send_request(
        &fixture.addr,
        "POST",
        "/session/sess-1/continue",
        Some(&body),
    );

    assert_eq!(response.status, 200);
    assert_eq!(response.body["session_id"], "sess-1");
    assert_eq!(response.body["turns"].as_array().map(Vec::len), Some(1));
    assert_eq!(response.body["turns"][0]["input"], "질문");
    assert_eq!(response.body["turns"][0]["output"], "답변");
}

/// 표시 스트림 라우트: 델타 이벤트와 종료 이벤트가 SSE 서식으로 옴.
#[test]
fn stream_route_returns_sse_events() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "첫 줄")).expect("append succeeds");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );

    let text = sse_text(&fixture.addr, "/session/sess-1/stream");

    assert!(text.contains("event: delta"));
    assert!(text.contains("첫 줄"));
    assert!(text.contains("event: end"));
}

/// 대기 목록 라우트: 승인 요청을 등록하면 대기 통보 이벤트가 옴.
#[test]
fn waiting_route_lists_pending_approvals() {
    // 서버가 볼 창구를 미리 만들어 점화에 넘김: 등록한 건이 라우트에서 보여야 함.
    let board = Arc::new(ApprovalBoard::new());
    let key = board
        .try_register(SESSION_OF_LIST, "파일 쓰기 확인", Duration::from_secs(60))
        .expect("register approval");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &board,
    );

    let text = sse_text(&fixture.addr, "/approval/waiting");

    assert!(text.contains("event: approval"));
    assert!(text.contains(&key));
    assert!(text.contains("pending"));
}

/// 결정 라우트: 등록한 승인에 결정을 정하면 결정 통보 이벤트가 옴.
#[test]
fn decision_route_reports_decision() {
    // 서버가 볼 같은 창구에 등록해야 결정 라우트가 그 건을 찾음.
    let board = Arc::new(ApprovalBoard::new());
    let key = board
        .try_register(SESSION_OF_LIST, "명령 실행 확인", Duration::from_secs(60))
        .expect("register approval");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &board,
    );

    let text = decision_text(&fixture.addr, &key, r#"{"decision":"allow"}"#);

    assert!(text.contains("event: decision"));
    assert!(text.contains("\"state\":\"decided\""));
    assert!(text.contains("\"approved\":true"));
}

/// 대기 목록 라우트: `/approvals`가 `make_router` 배선을 타고 대기 중 건을 싣고 옴.
#[test]
fn approvals_list_route_wired_through_router() {
    let board = Arc::new(ApprovalBoard::new());
    let key = board
        .try_register(SESSION_OF_LIST, "확인 요청", Duration::from_secs(60))
        .expect("register approval");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &board,
    );

    let text = sse_text(&fixture.addr, "/approvals");

    assert!(text.contains("event: approval"));
    assert!(text.contains(&key));
    assert!(text.contains("pending"));
}

/// 중간 지시 라우트: `/sessions/{id}/message`이 `make_router` 배선을 타고 지시를 쌓음.
#[test]
fn queue_route_wired_through_router() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let board = Arc::new(ApprovalBoard::new());
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &board,
    );

    let response = send_request(
        &fixture.addr,
        "POST",
        "/sessions/sess-1/message",
        Some(r#"{"message":"중간 지시"}"#),
    );

    assert_eq!(response.status, 200);
    assert_eq!(response.body["queued"], true);
}

/// 중간 지시 라우트: 없는 세션은 배선을 타고도 404가 옴.
#[test]
fn queue_route_of_missing_session_is_not_found() {
    let board = Arc::new(ApprovalBoard::new());
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        std::path::Path::new("."),
        &board,
    );

    let status = send_status(
        &fixture.addr,
        "POST",
        "/sessions/no-such/message",
        Some(r#"{"message":"중간 지시"}"#),
        Some(&bearer(TOKEN)),
    );

    assert_eq!(status, 404);
}

/// 세션 승인 회신 라우트: `/sessions/{id}/approval`이 `make_router` 배선을 타고 회신을 받음.
#[test]
fn session_approval_route_wired_through_router() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let board = Arc::new(ApprovalBoard::new());
    let key = board
        .try_register("sess-1", "파일 쓰기 확인", Duration::from_secs(60))
        .expect("register approval");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &board,
    );

    let text = approval_reply(&fixture.addr, "sess-1", r#"{"decision":"allow"}"#);

    assert!(text.contains("event: decision"));
    assert!(text.contains(&key));
    assert!(text.contains("\"approved\":true"));
}

/// 세션 승인 회신 라우트: 그 세션에 대기 건이 없으면 배선을 타고도 404가 옴.
#[test]
fn session_approval_route_without_waiting_request_is_not_found() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let board = Arc::new(ApprovalBoard::new());
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &board,
    );

    let status = send_status(
        &fixture.addr,
        "POST",
        "/sessions/sess-1/approval",
        Some(r#"{"decision":"allow"}"#),
        Some(&bearer(TOKEN)),
    );

    assert_eq!(status, 404);
}

/// `/approvals` 대기 등록에 쓰는 세션 ID. 목록 라우트는 세션을 보지 않으므로 한 값으로 둔다.
const SESSION_OF_LIST: &str = "sess-approvals-list";

/// 토큰 없는 요청은 401.
#[test]
fn routes_reject_without_token() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );
    let body = format!(r#"{{ "project": "{}" }}"#, project_path(ws.dir()));

    let status = send_status(
        &fixture.addr,
        "POST",
        "/session/sess-1/continue",
        Some(&body),
        None,
    );

    assert_eq!(status, 401);
}

/// 토큰이 틀린 요청도 401.
#[test]
fn routes_reject_wrong_token() {
    let ws = workspace();
    append_turn(ws.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");
    let fixture = ignite(
        &loopback_settings(free_port()),
        &fixed_token(TOKEN),
        None,
        ws.dir(),
        &Arc::new(ApprovalBoard::new()),
    );
    let body = format!(r#"{{ "project": "{}" }}"#, project_path(ws.dir()));

    let status = send_status(
        &fixture.addr,
        "POST",
        "/session/sess-1/continue",
        Some(&body),
        Some("Bearer wrong"),
    );

    assert_eq!(status, 401);
}

/// GET 요청의 상태 코드만.
fn get_status(addr: &str, path: &str) -> u16 {
    send_status(addr, "GET", path, None, Some(&bearer(TOKEN)))
}

/// 토큰 헤더를 골라 요청을 보내고 상태 코드만.
#[allow(clippy::expect_used)]
fn send_status(
    addr: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
    token: Option<&str>,
) -> u16 {
    let client = reqwest::blocking::Client::new();
    let url = format!("http://{addr}{path}");
    let mut request = client.request(method_of(method), &url);
    if let Some(token) = token {
        request = request.header("Authorization", token);
    }
    if let Some(body) = body {
        request = request.body(body.to_owned());
    }
    let response = request.send().expect("send request");
    response.status().as_u16()
}

/// 메서드 문자열을 reqwest 메서드로.
fn method_of(method: &str) -> reqwest::Method {
    match method {
        "GET" => reqwest::Method::GET,
        _ => reqwest::Method::POST,
    }
}

/// 요청 응답. 상태 코드와 본문 json.
struct Response {
    /// HTTP 상태 코드.
    status: u16,

    /// 본문 json(해석 실패면 빈 값).
    body: serde_json::Value,
}

/// 요청을 보내고 응답을 받음. 토큰 헤더는 자동 첨부.
#[allow(clippy::expect_used)]
fn send_request(addr: &str, method: &str, path: &str, body: Option<&str>) -> Response {
    let client = reqwest::blocking::Client::new();
    let url = format!("http://{addr}{path}");
    let mut request = client
        .request(method_of(method), &url)
        .header("Authorization", bearer(TOKEN));
    if let Some(body) = body {
        request = request.body(body.to_owned());
    }
    let response = request.send().expect("send request");
    let status = response.status().as_u16();
    let text = response.text().expect("read response");
    Response {
        status,
        body: serde_json::from_str(&text).unwrap_or_default(),
    }
}

/// SSE 요청을 보내고 본문 문자열을 받음.
#[allow(clippy::expect_used)]
fn sse_text(addr: &str, path: &str) -> String {
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(format!("http://{addr}{path}"))
        .header("Authorization", bearer(TOKEN))
        .send()
        .expect("send request");
    response.text().expect("read response")
}

/// 세션 승인 회신 라우트 요청. 본문 문자열을 돌려줌.
#[allow(clippy::expect_used)]
fn approval_reply(addr: &str, session_id: &str, body: &str) -> String {
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(format!("http://{addr}/sessions/{session_id}/approval"))
        .header("Authorization", bearer(TOKEN))
        .body(body.to_owned())
        .send()
        .expect("send request");
    response.text().expect("read response")
}

/// 결정 라우트 요청. 본문 문자열을 돌려줌.
#[allow(clippy::expect_used)]
fn decision_text(addr: &str, key: &str, body: &str) -> String {
    let client = reqwest::blocking::Client::new();
    let response = client
        .post(format!("http://{addr}/approval/{key}/decision"))
        .header("Authorization", bearer(TOKEN))
        .body(body.to_owned())
        .send()
        .expect("send request");
    response.text().expect("read response")
}

/// 인증 헤더 값.
fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

/// 프로젝트 경로를 json 문자열 값으로 씀(역슬래시 escapes 필요).
fn project_path(dir: &std::path::Path) -> String {
    dir.display().to_string().replace('\\', "\\\\")
}
