//! 서버에서 받는 메시지. 프레임 스트림에서 진단 알림을 골라 진단 목록으로 읽음.

use std::io::BufRead;
use std::io::BufReader;

use serde_json::Value;

use crate::tools::symbol::lsp::frame::take_frame;
use crate::tools::symbol::types::DiagnosticHit;

/// 빌린 버퍼 리더에서 `publishDiagnostics` 알림 1회를 수신(상주 세션 풀용).
pub(crate) fn wait_for_diagnostics_ref(
    reader: &mut BufReader<std::process::ChildStdout>,
) -> Result<Vec<DiagnosticHit>, &'static str> {
    let mut buffer = String::new();
    let mut line = String::new();
    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .map_err(|_| "server_start_failed")?;
        if read == 0 {
            return Err("server_start_failed");
        }
        buffer.push_str(&line);
        let Some((message, rest)) = take_frame(&buffer) else {
            continue;
        };
        buffer = rest;
        if message.get("method").and_then(Value::as_str) == Some("textDocument/publishDiagnostics")
        {
            return Ok(parse_diagnostics(&message));
        }
    }
}

/// 알림 메시지에서 진단 목록을 읽음.
fn parse_diagnostics(message: &Value) -> Vec<DiagnosticHit> {
    let Some(items) = message
        .get("params")
        .and_then(|params| params.get("diagnostics"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    items.iter().filter_map(diagnostic_of).collect()
}

/// 알림 하나를 진단으로 바꿈. 필드가 모자라면 건너뜀.
fn diagnostic_of(item: &Value) -> Option<DiagnosticHit> {
    let range = item.get("range")?;
    Some(DiagnosticHit {
        line: range.get("start")?.get("line")?.as_u64()? as usize,
        start_column: range.get("start")?.get("character")?.as_u64()? as usize,
        end_column: range.get("end")?.get("character")?.as_u64()? as usize,
        severity: item.get("severity").and_then(Value::as_u64).unwrap_or(1) as u8,
        message: item
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    })
}
