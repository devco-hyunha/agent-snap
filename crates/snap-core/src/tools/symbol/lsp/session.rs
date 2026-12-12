//! 서버 수명주기 세션. 요청·알림 순서만 맡는 본문과 워커 스레드 진입점.

use std::process::ChildStdin;
use std::process::ChildStdout;
use std::sync::mpsc;

use serde_json::Value;
use serde_json::json;

use crate::tools::symbol::lsp::session::receive::wait_for_diagnostics;
use crate::tools::symbol::lsp::session::send::open_document;
use crate::tools::symbol::lsp::session::send::path_to_uri;
use crate::tools::symbol::lsp::session::send::send_notification;
use crate::tools::symbol::lsp::session::send::send_request;
use crate::tools::symbol::types::DiagnosticHit;

mod receive;
mod send;

/// 서버 수명주기를 한 스레드에서 순서대로 진행하며 진단을 모음.
pub(crate) fn run_session(
    mut stdin: ChildStdin,
    stdout: ChildStdout,
    path: &std::path::Path,
    text: &str,
    sender: mpsc::Sender<Result<Vec<DiagnosticHit>, &'static str>>,
) {
    let outcome = session_body(&mut stdin, stdout, path, text);
    let _ = sender.send(outcome);
}

/// 요청·알림 순서만 맡는 세션 본문.
fn session_body(
    stdin: &mut ChildStdin,
    stdout: ChildStdout,
    path: &std::path::Path,
    text: &str,
) -> Result<Vec<DiagnosticHit>, &'static str> {
    send_request(stdin, 1, "initialize", json!({"capabilities": {}}))?;
    send_notification(stdin, "initialized", json!({}))?;
    open_document(stdin, path, text)?;
    let params = json!({"textDocument": {"uri": path_to_uri(path)}});
    send_request(stdin, 2, "textDocument/documentSymbol", params)?;
    let diagnostics = wait_for_diagnostics(std::io::BufReader::new(stdout))?;
    send_request(stdin, 3, "shutdown", Value::Null)?;
    send_notification(stdin, "exit", Value::Null)?;
    Ok(diagnostics)
}
