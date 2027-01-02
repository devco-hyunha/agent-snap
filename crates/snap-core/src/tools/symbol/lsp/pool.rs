//! 세션 단위 상주 LSP 프로세스 캐시·재사용·종료 정리 로직.

use std::io::BufReader;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;
use std::sync::OnceLock;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::Value;
use serde_json::json;

use crate::tools::symbol::lsp::pool_types::LiveServer;
pub use crate::tools::symbol::lsp::pool_types::LspSessionPool;
use crate::tools::symbol::lsp::servers::launch_for;
use crate::tools::symbol::lsp::session::receive_once;
use crate::tools::symbol::lsp::session::send_did_open;
use crate::tools::symbol::lsp::session::send_initialize;
use crate::tools::symbol::types::DiagnosticHit;

static SHARED_POOL: OnceLock<LspSessionPool> = OnceLock::new();

/// 프로세스 공유 세션 격리 LSP 풀 조회.
pub(crate) fn shared_pool() -> &'static LspSessionPool {
    SHARED_POOL.get_or_init(LspSessionPool::new)
}

/// 지정 세션·언어의 상주 LSP를 재사용(없으면 기동)해 파일 진단을 수집.
pub(crate) fn diagnose_in_session(
    pool: &LspSessionPool,
    session_id: &str,
    path: &Path,
    text: &str,
    language: &str,
    timeout: Duration,
) -> Result<Vec<DiagnosticHit>, &'static str> {
    let key = (session_id.to_owned(), language.to_owned());
    let Ok(mut map) = pool.servers.lock() else {
        return Err("server_locked");
    };
    if !map.contains_key(&key) {
        let server = spawn_server(language)?;
        map.insert(key.clone(), server);
    }
    let Some(server) = map.get_mut(&key) else {
        return Err("server_missing");
    };
    let Some(stdout) = server.stdout.take() else {
        map.remove(&key);
        return Err("server_busy");
    };
    if send_did_open(&mut server.stdin, path, text).is_err() {
        map.remove(&key);
        return Err("write_failed");
    }
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let res = receive_once(&mut reader);
        let _ = tx.send((res, reader.into_inner()));
    });
    match rx.recv_timeout(timeout) {
        Ok((outcome, restored_stdout)) => {
            server.stdout = Some(restored_stdout);
            outcome
        }
        Err(_) => {
            map.remove(&key);
            Err("timeout")
        }
    }
}

/// 지정한 세션의 캐시된 LSP 프로세스만 종료·정리(다른 활성 세션 보존).
pub(crate) fn shutdown_session(pool: &LspSessionPool, session_id: &str) {
    if let Ok(mut map) = pool.servers.lock() {
        map.retain(|(sid, _), _| sid != session_id);
    }
}

/// 프로세스 종료 시 상주 중인 모든 LSP 자식 프로세스를 일괄 회수.
pub(crate) fn shutdown_all_sessions(pool: &LspSessionPool) {
    if let Ok(mut map) = pool.servers.lock() {
        map.clear();
    }
}

/// 언어별 LSP 자식 프로세스 1회 기동 및 `initialize`/`initialized` 수행.
fn spawn_server(language: &str) -> Result<LiveServer, &'static str> {
    let launch = launch_for(language).ok_or("server_missing")?;
    let mut child = Command::new(&launch.command)
        .args(&launch.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "server_start_failed")?;
    let mut stdin = child.stdin.take().ok_or("server_start_failed")?;
    let stdout = child.stdout.take().ok_or("server_start_failed")?;
    send_initialize(
        &mut stdin,
        json!({"capabilities": Value::Object(Default::default())}),
    )?;
    Ok(LiveServer {
        child,
        stdin,
        stdout: Some(stdout),
        next_id: 2,
    })
}
