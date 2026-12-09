//! 채널 창구·드롭. 브리지 스레드에 요청을 보내고 시간 상한 안에서 결과를 기다림.

use std::sync::mpsc;
use std::time::Duration;

use rmcp::model::Tool;

use crate::consts::mcp::MCP_CALL_TIMEOUT_SECONDS;
use crate::locale::mcp::MCP_CALL_FAILED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::mcp::session_bridge::jobs::JobKind;
use crate::tools::mcp::session_bridge::jobs::JobReply;
use crate::tools::mcp::session_bridge::jobs::JobRequest;

/// 브리지 스레드가 준비한 세션 묶음. 도구 목록·요청 창구·스레드 손을 함께 듦.
pub struct BridgeSession {
    /// 연결 때 브리지 런타임에서 받아 둔 도구 목록. 등록 목록 조립에 씀.
    tools: Vec<Tool>,
    /// 목록 조회·호출을 보내는 창구. 브리지 스레드가 결과를 돌려줌.
    /// 드롭에서 닫으므로 감싸 둔다.
    sender: Option<mpsc::Sender<JobRequest>>,
    /// 브리지 스레드 손. 드롭으로 함께 끝냄.
    _worker: std::thread::JoinHandle<()>,
}

impl BridgeSession {
    /// 연결 준비 결과를 창구 묶음으로 조립함. 연결 스레드 손은 드롭으로 함께 끝냄.
    pub(super) fn new(
        tools: Vec<Tool>,
        sender: mpsc::Sender<JobRequest>,
        worker: std::thread::JoinHandle<()>,
    ) -> Self {
        Self {
            tools,
            sender: Some(sender),
            _worker: worker,
        }
    }

    /// 연결 때 브리지 런타임에서 받아 둔 도구 목록. 등록 목록 조립에 씀.
    #[must_use]
    pub fn tools(&self) -> &[Tool] {
        &self.tools
    }

    /// 도구 하나를 인자와 함께 브리지 스레드의 세션으로 부르고 결과를 기다림.
    /// 시간 상한(120초)이 지나면 실패 한 줄.
    #[must_use]
    pub fn call_tool(&self, name: &str, arguments: &serde_json::Value) -> ToolOutcome {
        let reply = self.request(JobKind::CallTool {
            name: name.to_owned(),
            arguments: arguments.clone(),
        });
        match reply {
            Some(JobReply::Outcome(outcome)) => outcome,
            _ => failure(MCP_CALL_FAILED.to_owned()),
        }
    }

    /// 브리지 스레드에서 도구 목록 조회를 한 번 하고 결과를 받음.
    /// 시간 상한(120초)이 지나면 빈 목록.
    #[must_use]
    pub fn list_tools(&self) -> Vec<Tool> {
        let reply = self.request(JobKind::ListTools);
        match reply {
            Some(JobReply::Tools(tools)) => tools,
            _ => Vec::new(),
        }
    }

    /// 작업 하나를 브리지로 보내고 시간 상한 안에서 결과를 기다림.
    /// 채널이 끊기거나 시간 상한이 지나면 없음.
    fn request(&self, kind: JobKind) -> Option<JobReply> {
        let Some(sender) = &self.sender else {
            return None;
        };
        let (reply_sender, reply_receiver) = mpsc::channel();
        let job = JobRequest {
            kind,
            reply: reply_sender,
        };
        if sender.send(job).is_err() {
            return None;
        }
        // 대기 스레드는 런타임 밖이므로 시간 상한은 표준 대기 상한으로 건다.
        reply_receiver
            .recv_timeout(Duration::from_secs(MCP_CALL_TIMEOUT_SECONDS))
            .ok()
    }
}

impl Drop for BridgeSession {
    fn drop(&mut self) {
        // 채널을 닫으면 브리지 스레드가 루프를 끝내고 세션과 런타임을 함께 내보냄.
        // 스레드 조인은 여기서 하지 않고 손(_worker)이 뒤에서 내보냄 — 세션 드롭이
        // 작업 루프 종료를 기다릴 수 있어 같은 스레드에서 조인을 기다리면 교착이 남.
        self.sender = None;
    }
}
