//! MCP 서버 연결 세션. 선언 하나로 클라이언트를 붙이고 도구 목록·호출을 받음.
//! 연결은 이중 시대(`ClientLifecycleMode::Auto`)로 하고, 레거시 서버는 프로브 실패 시
//! `initialize`로 폴백. 전송은 stdio·원격 둘.

use rmcp::ClientServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::model::ClientCapabilities;
use rmcp::model::ClientConfig;
use rmcp::model::Implementation;
use rmcp::model::ProtocolVersion;
use rmcp::model::Tool;
use rmcp::service::RoleClient;
use rmcp::service::RunningService;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::TokioChildProcess;
use tokio::process::Command;

use crate::consts::mcp::MCP_TRANSPORT_REMOTE;
use crate::consts::mcp::MCP_TRANSPORT_STDIO;
use crate::locale::mcp::MCP_CALL_FAILED;
use crate::locale::mcp::MCP_CONNECT_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::mcp::decl::McpServerDecl;
use crate::tools::mcp::result_render::outcome_of;

/// 연결된 서버 세션 하나. 등록·호출이 이 세션만 통해 서버와 대화.
pub struct McpSession {
    /// 실행 중인 클라이언트 서비스. `Send + Sync`라 도구 트레이트에 그대로 들어감.
    service: RunningService<RoleClient, ClientConfig>,
}

impl McpSession {
    /// 선언 하나로 세션을 연다. 실패하면 연결 실패 한 줄.
    pub async fn connect(decl: &McpServerDecl) -> Result<Self, String> {
        match decl.transport.as_str() {
            MCP_TRANSPORT_STDIO => Self::connect_stdio(decl).await,
            MCP_TRANSPORT_REMOTE => Self::connect_remote(decl).await,
            _ => Err(MCP_CONNECT_FAILED.to_owned()),
        }
    }

    /// 이 서버가 밝힌 도구 목록을 받음. 실패하면 빈 목록.
    pub async fn list_tools(&self) -> Vec<Tool> {
        self.service.list_all_tools().await.unwrap_or_default()
    }

    /// 도구 하나를 인자와 함께 호출하고 도구 결과로 옮김.
    pub async fn call_tool(&self, tool: &str, arguments: &serde_json::Value) -> ToolOutcome {
        let params = CallToolRequestParams::new(tool.to_owned());
        let params = match arguments.as_object() {
            Some(map) => params.with_arguments(map.clone()),
            None => params,
        };
        match self.service.call_tool(params).await {
            Ok(result) => outcome_of(&result),
            Err(_) => failure(MCP_CALL_FAILED.to_owned()),
        }
    }

    /// stdio 전송으로 세션 열기. 서버를 자식 프로세스로 띄우고 이중 시대 연결 시도.
    async fn connect_stdio(decl: &McpServerDecl) -> Result<McpSession, String> {
        let transport = TokioChildProcess::new(Command::new(&decl.command))
            .map_err(|_| MCP_CONNECT_FAILED.to_owned())?;
        serve_auto(transport).await
    }

    /// 원격(Streamable HTTP) 전송으로 세션 열기. 서버 주소로 이중 시대 연결 시도.
    async fn connect_remote(decl: &McpServerDecl) -> Result<McpSession, String> {
        let transport = StreamableHttpClientTransport::from_uri(decl.url.clone());
        serve_auto(transport).await
    }
}

/// 이중 시대 연결 한 번. 신규 규격을 기본으로 하고, 프로브 실패 시
/// `initialize`로 폴백. 폴백 판정(프로브 실패·오류 코드 무관)은 rmcp가 맡음.
async fn serve_auto<T, E, A>(transport: T) -> Result<McpSession, String>
where
    T: rmcp::transport::IntoTransport<RoleClient, E, A>,
    E: std::error::Error + Send + Sync + 'static,
{
    let service = client_config()
        .serve_with_lifecycle(
            transport,
            rmcp::ClientLifecycleMode::Auto {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
                legacy_version: Some(ProtocolVersion::V_2025_11_25),
            },
        )
        .await
        .map_err(|_| MCP_CONNECT_FAILED.to_owned())?;
    Ok(McpSession { service })
}

/// 클라이언트 신원 선언 하나를 만듦. 능력 선언은 빈 기본값을 씀.
fn client_config() -> ClientConfig {
    ClientConfig::new(
        ClientCapabilities::default(),
        Implementation::new("snap", env!("CARGO_PKG_VERSION")),
    )
}
