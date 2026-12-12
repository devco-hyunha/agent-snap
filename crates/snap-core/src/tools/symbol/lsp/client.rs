//! 언어 서버 하나를 온디맨드로 띄워 파일 진단을 받는 최소 클라이언트.
//! 프로세스 기동·대기 상한만 맡고, 메시지 왕복은 `lsp/session`이 맡음.

use std::process::Command;
use std::process::Stdio;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::consts::symbol::SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS;
use crate::tools::symbol::lsp::servers::launch_for;
use crate::tools::symbol::lsp::session::run_session;
use crate::tools::symbol::types::DiagnosticHit;

/// 파일 하나를 열어 진단을 받음. 서버가 없거나 실패하면 실패 사유 코드.
/// 진단 대기는 시간 상한을 넘기면 `timeout`으로 멈춤.
#[must_use = "진단 결과를 호출부가 써야 함"]
pub fn diagnostics_for_file(
    path: &std::path::Path,
    text: &str,
    language: &str,
) -> Result<Vec<DiagnosticHit>, &'static str> {
    let launch = launch_for(language).ok_or("server_missing")?;
    let mut child = Command::new(&launch.command)
        .args(&launch.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "server_start_failed")?;
    let stdin = child.stdin.take().ok_or("server_start_failed")?;
    let stdout = child.stdout.take().ok_or("server_start_failed")?;
    let (sender, receiver) = mpsc::channel();
    // 워커는 borrowed 경로를 소유로 옮겨 써야 빌림이 함수 밖으로 새지 않음.
    let owned_path = path.to_path_buf();
    let owned_text = text.to_owned();
    thread::spawn(move || run_session(stdin, stdout, &owned_path, &owned_text, sender));
    let deadline = Duration::from_secs(SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS);
    let outcome = receiver.recv_timeout(deadline).unwrap_or(Err("timeout"));
    let _ = child.kill();
    let _ = child.wait();
    outcome
}
