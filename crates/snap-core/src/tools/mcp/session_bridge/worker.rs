//! 브리지 스레드 루프. 전용 런타임에 세션을 띄우고 요청을 받아 돌림.

use std::sync::mpsc;
use std::time::Duration;

use tokio::runtime::Builder;

use crate::consts::mcp::MCP_CALL_TIMEOUT_SECONDS;
use crate::locale::mcp::MCP_CALL_FAILED;
use crate::tools::failure;
use crate::tools::mcp::decl::McpServerDecl;
use crate::tools::mcp::session::McpSession;
use crate::tools::mcp::session_bridge::jobs::JobKind;
use crate::tools::mcp::session_bridge::jobs::JobReply;
use crate::tools::mcp::session_bridge::jobs::JobRequest;

/// 브리지 스레드 한가운데. 전용 런타임을 만들어 세션을 띄우고, 같은 런타임에서
/// 도구 목록을 받아 준비 결과(목록·요청 창구)를 보냄.
pub(super) fn run_bridge(
    decl: McpServerDecl,
    ready_sender: mpsc::Sender<(Vec<rmcp::model::Tool>, mpsc::Sender<JobRequest>)>,
) {
    let Ok(runtime) = Builder::new_current_thread().enable_all().build() else {
        return;
    };
    let Ok(session) = runtime.block_on(McpSession::connect(&decl)) else {
        return;
    };
    // 도구 목록 조회도 서버 응답이 필요하니 세션과 같은 런타임에서 돌림.
    let tools = runtime.block_on(session.list_tools());
    let (sender, receiver) = mpsc::channel::<JobRequest>();
    if ready_sender.send((tools, sender)).is_err() {
        return;
    }
    // 준비 결과를 보낸 뒤에는 요청을 받아 돌림. 요청 채널이 닫히면 끝나고
    // 런타임.drop으로 세션 작업 루프와 함께 내보냄.
    runtime.block_on(serve_jobs(session, receiver));
}

/// 브리지 런타임에서 요청을 받아 세션으로 부르고 결과를 돌려줌.
/// 요청 채널이 닫히면(브리지 드롭) 이 함수도 끝남.
async fn serve_jobs(session: McpSession, receiver: mpsc::Receiver<JobRequest>) {
    let (job_sender, mut job_receiver) = tokio::sync::mpsc::channel::<JobRequest>(8);
    let waiter = tokio::task::spawn_blocking(move || {
        while let Ok(job) = receiver.recv() {
            if job_sender.blocking_send(job).is_err() {
                break;
            }
        }
    });
    while let Some(job) = job_receiver.recv().await {
        let reply = match job.kind {
            JobKind::ListTools => JobReply::Tools(session.list_tools().await),
            JobKind::CallTool { name, arguments } => {
                let outcome = tokio::time::timeout(
                    Duration::from_secs(MCP_CALL_TIMEOUT_SECONDS),
                    session.call_tool(&name, &arguments),
                )
                .await
                .unwrap_or_else(|_| failure(MCP_CALL_FAILED.to_owned()));
                JobReply::Outcome(outcome)
            }
        };
        let _ = job.reply.send(reply);
    }
    // 요청 측이 채널을 닫았으므로 대기 워커도 곧 끝남. 손만 정리.
    let _ = waiter.await;
}
