//! 이중 시대 연결 폴백 시험. `ClientLifecycleMode::Auto`로 연결할 때
//! 프로브 실패 시 `initialize`로 폴백하는지 `snap_core` 세션 코드로 확인.
//!
//! 세션 연결 코드는 자식 프로세스를 띄움. 자식 명령으로 레거시 서버 중계
//! 명령(실행 파일 재실행 없는 파이썬 표준 입력 스크립트)을 써서, 자식이 표준
//! 입출력으로 레거시 서버 재료를 돌림. 레거시 서버는 `server/discover`
//! 프로브에 오류로 답하므로 폴백 경로가 탐. 연결 후 도구 목록과 호출이
//! 레거시 서버와 왕복하는지까지 확인. 네트워크 없이 확인.

use snap_core::consts::mcp::MCP_APPROVAL_ALLOW_LIST;
use snap_core::consts::mcp::MCP_TRANSPORT_STDIO;
use snap_core::locale::mcp::MCP_CONNECT_FAILED;
use snap_core::tools::mcp::decl::McpServerDecl;
use snap_core::tools::mcp::session::McpSession;

use crate::materials::legacy_server_command;

/// 프로브에 오류로 답하는 레거시 서버 연결 시 폴백과 도구 목록·호출 왕복.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn legacy_probe_failure_falls_back_and_round_trips() {
    // 자식 명령으로 쓸 레거시 서버 중계 명령을 임시 폴더에 준비.
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let command = legacy_server_command(temp.path());

    let decl = McpServerDecl {
        name: "legacy".into(),
        transport: MCP_TRANSPORT_STDIO.into(),
        command,
        url: String::new(),
        approval_mode: MCP_APPROVAL_ALLOW_LIST.into(),
    };

    // 연결: 프로브 실패 → initialize 폴백 경로가 타야 함.
    let session = match McpSession::connect(&decl).await {
        Ok(session) => session,
        Err(error) => panic!("레거시 서버는 폴백으로 연결됨: {error}"),
    };

    // 도구 목록: 레거시 서버가 밝힌 도구 하나가 들어옴.
    let tools = session.list_tools().await;
    assert_eq!(tools.len(), 1, "레거시 서버 도구 하나를 받음");
    assert_eq!(
        tools[0].name.as_ref(),
        "echo",
        "서버가 밝힌 도구 이름 그대로"
    );

    // 호출: 레거시 서버와 왕복해 텍스트 결과를 받음.
    let arguments = serde_json::json!({"text": "hello"});
    let outcome = session.call_tool("echo", &arguments).await.to_string();
    assert!(
        outcome.contains("echo ran"),
        "호출 결과가 레거시 서버에서 옴: {outcome}"
    );
}

/// 존재하지 않는 명령 연결 시 폴백을 타도 실패로 끝남. 오류 문구는 한 줄.
#[tokio::test]
async fn failed_connection_reports_one_line_error() {
    let decl = McpServerDecl {
        name: "missing".into(),
        transport: MCP_TRANSPORT_STDIO.into(),
        command: "snap-nonexistent-command-000".into(),
        url: String::new(),
        approval_mode: MCP_APPROVAL_ALLOW_LIST.into(),
    };

    let result = McpSession::connect(&decl).await;
    let error = match result {
        Ok(_) => panic!("연결 실패하면 오류"),
        Err(error) => error,
    };
    assert_eq!(
        error, MCP_CONNECT_FAILED,
        "연결 실패 문구는 로케일 한 줄 그대로"
    );
}
