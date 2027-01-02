//! 서버 수명주기 세션. 요청·알림 순서만 맡는 본문과 워커 스레드 진입점.

use std::process::ChildStdin;
use std::process::ChildStdout;

use serde_json::Value;
use serde_json::json;

use crate::tools::symbol::lsp::session::send::open_document;
use crate::tools::symbol::lsp::session::send::send_notification;
use crate::tools::symbol::lsp::session::send::send_request;
use crate::tools::symbol::types::DiagnosticHit;

mod receive;
mod send;

/// 초기화 요청·알림 전송(상주 세션 풀용).
pub(crate) fn send_initialize(stdin: &mut ChildStdin, params: Value) -> Result<(), &'static str> {
    send_request(stdin, 1, "initialize", params)?;
    send_notification(stdin, "initialized", json!({}))
}

/// 파일 열기 알림 전송(상주 세션 풀용).
pub(crate) fn send_did_open(
    stdin: &mut ChildStdin,
    path: &std::path::Path,
    text: &str,
) -> Result<(), &'static str> {
    open_document(stdin, path, text)
}

/// 상주 세션 풀에서 진단 알림 1회 수신.
pub(crate) fn receive_once(
    reader: &mut std::io::BufReader<ChildStdout>,
) -> Result<Vec<DiagnosticHit>, &'static str> {
    receive::wait_for_diagnostics_ref(reader)
}

/// 종료 요청·알림 전송(상주 세션 풀용).
pub(crate) fn send_shutdown(stdin: &mut ChildStdin, id: i64) -> Result<(), &'static str> {
    send_request(stdin, id, "shutdown", Value::Null)?;
    send_notification(stdin, "exit", Value::Null)
}
