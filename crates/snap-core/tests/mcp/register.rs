//! 등록 참여 경로 시험. `register_decls`·`McpTool`·`list_tools`가
//! 실제로 등록 목록과 루프 호출 경로에 참여하는지 확인.
//!
//! 세션 연결 코드는 자식 프로세스를 띄움. 자식 명령으로 레거시 서버 중계
//! 명령(실행 파일 재실행 없는 파이썬 표준 입력 스크립트)을 써서, 자식이 표준
//! 입출력으로 레거시 서버 재료를 돌림. 등록 후 도구 목록 조회와 실행이
//! 레거시 서버와 왕복하는지까지 확인. 네트워크 없이 확인.
//! 임시 폴더·설정 재료는 `materials::register_setup`이 맡음.

use std::sync::Arc;

use snap_core::agent::RecordedToolCall;
use snap_core::agent::run_call;
use snap_core::consts::mcp::MCP_APPROVAL_ALLOW_LIST;
use snap_core::consts::mcp::MCP_TRANSPORT_STDIO;
use snap_core::tools::RuleRow;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolRegistry;
use snap_core::tools::mcp::decl::McpServerDecl;
use snap_core::tools::mcp::register::register_decls;
use snap_core::tools::mcp::tool::McpTool;
use tokio_util::sync::CancellationToken;

use crate::common_approver::AllowAll;
use crate::materials::legacy_server_command;
use crate::materials::register_setup::TestWorkspace;
use crate::materials::register_setup::test_config;

/// 선언 하나로 등록 참여: 세션이 밝힌 도구가 등록 목록에 들어오고 실행이 통함.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn registered_tools_join_loop_and_run() {
    // 자식 명령으로 쓸 레거시 서버 중계 명령을 임시 폴더에 준비.
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let command = legacy_server_command(temp.path());

    // 등록: 선언 하나로 세션을 열고 밝힌 도구만 등록 목록에 넣음.
    let mut registry = ToolRegistry::new();
    let decls = vec![McpServerDecl {
        name: "legacy".into(),
        transport: MCP_TRANSPORT_STDIO.into(),
        command,
        url: String::new(),
        approval_mode: MCP_APPROVAL_ALLOW_LIST.into(),
    }];
    let rules: Vec<RuleRow> = Vec::new();
    register_decls(&mut registry, &decls, &rules).await;

    assert_eq!(registry.len(), 1, "레거시 서버 도구 하나가 등록됨");
    let tool = registry.find("echo").expect("test finds registered tool");
    assert_eq!(tool.name(), "echo", "등록 이름은 서버가 밝힌 이름 그대로");
    assert_eq!(
        tool.description(),
        "인자를 그대로 돌려주는 시험 도구",
        "등록 설명은 서버가 밝힌 설명 그대로"
    );
    assert_eq!(
        tool.schema(),
        serde_json::json!({"type": "object"}),
        "등록 스키마는 서버가 밝힌 스키마 그대로"
    );

    // 실행: 쓰기 판정이 없는 도구는 승인 없이 루프 경로를 타고 레거시 서버와 왕복.
    let workspace = TestWorkspace::new();
    let config = test_config();
    let context = ToolContext::new(
        &workspace.dir,
        &workspace.config_dir,
        &config,
        &AllowAll,
        CancellationToken::new(),
        &workspace.background,
    );
    let call = RecordedToolCall::new(None, "echo", "{\"text\": \"hi\"}");
    let text = run_call(&call, &registry, &context).await;
    assert!(
        text.contains("echo ran"),
        "등록된 도구가 레거시 서버를 실행함: {text}"
    );
}

/// `McpTool` 직접 만들기: 이름·설명·쓰기 판정이 서버 값과 모드대로인지 확인.
#[allow(clippy::expect_used)]
#[tokio::test]
async fn mcp_tool_carries_server_values() {
    // 직접 만든 도구는 실행 확인에 쓰지 않는다. 브리지는 실제 연결 하나로 채움.
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let command = legacy_server_command(temp.path());
    let decl = McpServerDecl {
        name: "legacy".into(),
        transport: MCP_TRANSPORT_STDIO.into(),
        command,
        url: String::new(),
        approval_mode: MCP_APPROVAL_ALLOW_LIST.into(),
    };
    let bridge =
        snap_core::tools::mcp::session_bridge::connect(&decl).expect("test connects legacy server");

    let tool = McpTool {
        name: "echo".into(),
        description: "시험 도구".into(),
        schema: serde_json::json!({"type": "object"}),
        writes: false,
        server: decl,
        bridge: Arc::new(bridge),
        rules: Arc::new(Vec::new()),
    };
    assert_eq!(tool.name(), "echo", "도구 이름은 서버 값 그대로");
    assert_eq!(
        tool.description(),
        "시험 도구",
        "도구 설명은 서버 값 그대로"
    );
    assert!(
        !tool.executes_writes(),
        "읽기 도구 + 허용 목록 모드는 승인 대상 아님"
    );
}
