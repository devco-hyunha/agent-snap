//! 스레드·런타임 연결. 선언 하나로 전용 스레드 런타임에 세션을 띄움.

use std::sync::mpsc;

use crate::locale::mcp::MCP_CONNECT_FAILED;
use crate::tools::mcp::decl::McpServerDecl;
use crate::tools::mcp::session_bridge::window::BridgeSession;
use crate::tools::mcp::session_bridge::worker::run_bridge;

/// 선언 하나로 전용 스레드 런타임에 세션을 띄움. 실패하면 연결 실패 한 줄.
/// 실패한 스레드는 손을 조인해 남지 않게 함.
pub fn connect(decl: &McpServerDecl) -> Result<BridgeSession, String> {
    let (ready_sender, ready_receiver) = mpsc::channel();
    let decl = decl.clone();
    let Ok(worker) = std::thread::Builder::new().spawn(move || run_bridge(decl, ready_sender))
    else {
        return Err(MCP_CONNECT_FAILED.to_owned());
    };
    let (tools, sender) = match ready_receiver.recv() {
        Ok(pair) => pair,
        Err(_) => {
            // 연결 실패로 스레드가 일찍 끝났음. 손을 조인하고 실패 한 줄.
            let _ = worker.join();
            return Err(MCP_CONNECT_FAILED.to_owned());
        }
    };
    Ok(BridgeSession::new(tools, sender, worker))
}
