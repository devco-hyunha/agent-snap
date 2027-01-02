//! 세션 단위 LSP 풀 데이터 타입(로직 분리).

use std::collections::HashMap;
use std::process::Child;
use std::process::ChildStdin;
use std::process::ChildStdout;
use std::sync::Mutex;

use crate::tools::symbol::lsp::session::send_shutdown;

/// 언어별 상주 LSP 자식 프로세스 핸들.
pub(super) struct LiveServer {
    pub child: Child,
    pub stdin: ChildStdin,
    pub stdout: Option<ChildStdout>,
    pub next_id: i64,
}

impl Drop for LiveServer {
    fn drop(&mut self) {
        let _ = send_shutdown(&mut self.stdin, self.next_id);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 세션별·언어별 상주 LSP 프로세스 풀. 키는 `(session_id, language)`.
#[derive(Default)]
pub struct LspSessionPool {
    pub(super) servers: Mutex<HashMap<(String, String), LiveServer>>,
}

impl LspSessionPool {
    /// 빈 LSP 풀 생성.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}
