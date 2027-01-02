//! 언어 서버 세션 풀을 통해 파일 진단을 요청하는 클라이언트 진입점.

use std::time::Duration;

use crate::consts::symbol::SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS;
use crate::tools::symbol::lsp::pool::diagnose_in_session;
use crate::tools::symbol::lsp::pool::shared_pool;
use crate::tools::symbol::lsp::pool::shutdown_all_sessions;
use crate::tools::symbol::lsp::pool::shutdown_session;
use crate::tools::symbol::types::DiagnosticHit;

/// 지정한 세션 키로 파일 하나를 열어 진단을 받음. 시간 상한 초과 시 `timeout`.
#[must_use = "진단 결과를 호출부가 써야 함"]
pub fn diagnostics_for_file(
    session_id: &str,
    path: &std::path::Path,
    text: &str,
    language: &str,
) -> Result<Vec<DiagnosticHit>, &'static str> {
    let deadline = Duration::from_secs(SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS);
    diagnose_in_session(shared_pool(), session_id, path, text, language, deadline)
}

/// 지정한 세션의 상주 LSP 프로세스만 종료·정리(다른 활성 세션 영향 없음).
pub fn shutdown_lsp_session(session_id: &str) {
    shutdown_session(shared_pool(), session_id);
}

/// 앱 종료 시 상주 중인 모든 LSP 프로세스를 일괄 정리.
pub fn shutdown_all_lsp_sessions() {
    shutdown_all_sessions(shared_pool());
}
