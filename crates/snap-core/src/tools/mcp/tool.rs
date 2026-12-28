//! MCP 서버 도구의 `Tool` 트레이트 구현. 등록 목록 참여와 실행 연결만 맡음.
//! 이름·설명·인자 스키마는 서버가 밝힌 값 그대로 등록하고, 실행은 브리지(`session_bridge`)로 세션 런타임에 보냄.

use std::sync::Arc;

use serde_json::Value;

use crate::locale::agent::TOOL_APPROVAL_REJECTED;
use crate::locale::mcp::MCP_CALL_FAILED;
use crate::tools::RuleRow;
use crate::tools::RuleVerdict;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::mcp::approval_mode::mode_of_name;
use crate::tools::mcp::mode_rules::approval_required;
use crate::tools::mcp::mode_rules::tool_verdict;
use crate::tools::mcp::session_bridge::BridgeSession;

/// MCP 서버 도구가 루프에 참여하는 창구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct McpTool {
    /// 등록 목록 조회 키. 서버가 밝힌 도구 이름 그대로 둠.
    pub name: String,

    /// 모델이 도구를 고르는 데 쓰는 설명. 서버가 없으면 빈 문자열.
    pub description: String,

    /// 인자 JSON 스키마. 서버가 밝힌 `input_schema` 그대로.
    pub schema: Value,

    /// 서버가 밝힌 쓰기 힌트. 모드와 결합해 승인 대상을 정함.
    pub writes: bool,

    /// 소속 서버 선언. 승인 모드·와일드카드 매칭에 씀.
    pub server: crate::tools::mcp::decl::McpServerDecl,

    /// 소속 서버 연결 브리지. 실행이 이 브리지로 세션 런타임에 호출을 보냄.
    pub bridge: Arc<BridgeSession>,

    /// 승인 판정에 쓰는 규칙 행 목록. 설정에서 읽은 규칙을 그대로 받음.
    pub rules: Arc<Vec<RuleRow>>,
}

impl McpTool {
    /// 모드와 규칙 목록이 정한 이 도구의 최종 판정.
    #[must_use]
    pub fn verdict(&self) -> RuleVerdict {
        tool_verdict(
            mode_of_name(&self.server.approval_mode),
            &self.name,
            &self.server.name,
            self.writes,
            &self.rules,
        )
    }

    /// 모드와 규칙 목록이 정한 이 도구의 승인 여부.
    #[must_use]
    pub fn approval_required(&self) -> bool {
        approval_required(
            mode_of_name(&self.server.approval_mode),
            &self.name,
            &self.server.name,
            self.writes,
            &self.rules,
        )
    }
}

#[async_trait::async_trait]
impl Tool for McpTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn schema(&self) -> Value {
        self.schema.clone()
    }

    fn executes_writes(&self) -> bool {
        self.approval_required()
    }

    fn is_denied(&self) -> bool {
        self.verdict() == RuleVerdict::Deny
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    /// 도구 실행 한 번. 호출은 브리지 스레드의 세션 런타임으로 가고,
    /// 이 경로는 시간 상한 안에서 결과를 기다림(채널 대기는 블록킹이라 워커 스레드로 넘겨 실행).
    async fn execute(&self, _context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        if self.verdict() == RuleVerdict::Deny {
            return failure(format!("{TOOL_APPROVAL_REJECTED}: {}", self.name));
        }
        let bridge = Arc::clone(&self.bridge);
        let name = self.name.clone();
        let arguments = arguments.clone();
        tokio::task::spawn_blocking(move || bridge.call_tool(&name, &arguments))
            .await
            .unwrap_or_else(|_| failure(MCP_CALL_FAILED.to_owned()))
    }
}
