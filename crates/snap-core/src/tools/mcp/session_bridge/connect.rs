//! 스레드·런타임 연결. 선언 하나로 전용 스레드 런타임에 세션을 띄움.

use std::sync::mpsc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use crate::consts::mcp::MCP_CONNECT_TIMEOUT_SECONDS;
use crate::locale::mcp::MCP_CONNECT_FAILED;
use crate::tools::mcp::decl::McpServerDecl;
use crate::tools::mcp::session_bridge::window::BridgeSession;
use crate::tools::mcp::session_bridge::worker::run_bridge;

/// 선언 하나로 전용 스레드 런타임에 세션을 띄움. 실패·시간 초과하면 연결 실패 한 줄.
/// 조기 종료된 스레드는 조인해 남지 않게 함.
pub fn connect(decl: &McpServerDecl) -> Result<BridgeSession, String> {
    let (ready_sender, ready_receiver) = mpsc::channel();
    let decl = decl.clone();
    let Ok(worker) = std::thread::Builder::new().spawn(move || run_bridge(decl, ready_sender))
    else {
        return Err(MCP_CONNECT_FAILED.to_owned());
    };
    let (tools, sender) =
        match ready_receiver.recv_timeout(Duration::from_secs(MCP_CONNECT_TIMEOUT_SECONDS)) {
            Ok(pair) => pair,
            Err(RecvTimeoutError::Disconnected) => {
                // 연결 실패로 스레드가 일찍 끝났음. 손을 조인하고 실패 한 줄.
                let _ = worker.join();
                return Err(MCP_CONNECT_FAILED.to_owned());
            }
            Err(RecvTimeoutError::Timeout) => {
                // 응답 대기 시간 초과. 블로킹 방지를 위해 join하지 않고 즉시 실패 반환.
                return Err(MCP_CONNECT_FAILED.to_owned());
            }
        };
    Ok(BridgeSession::new(tools, sender, worker))
}
