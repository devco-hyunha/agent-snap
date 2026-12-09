//! 서버로 보내는 메시지. 요청·알림·문서 열기 알림과 프레임 쓰기를 맡음.

use std::io::Write as _;
use std::process::ChildStdin;

use serde_json::Value;
use serde_json::json;

use crate::tools::symbol::lsp::frame::encode_frame;

/// 요청 하나를 보냄. 식별자 응답 대기는 세션이 프레임 스트림에서 거름.
pub(crate) fn send_request(
    stdin: &mut ChildStdin,
    id: i64,
    method: &str,
    params: Value,
) -> Result<(), &'static str> {
    let message = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    write_frame(stdin, &encode_frame(&message))
}

/// 알림 하나를 보냄. 응답 기다림 없음.
pub(crate) fn send_notification(
    stdin: &mut ChildStdin,
    method: &str,
    params: Value,
) -> Result<(), &'static str> {
    let message = json!({"jsonrpc": "2.0", "method": method, "params": params});
    write_frame(stdin, &encode_frame(&message))
}

/// 파일 문서를 열어 서버에 알림.
pub(crate) fn open_document(
    stdin: &mut ChildStdin,
    path: &std::path::Path,
    text: &str,
) -> Result<(), &'static str> {
    let params = json!({
        "textDocument": {"uri": path_to_uri(path), "languageId": "", "version": 1, "text": text},
    });
    send_notification(stdin, "textDocument/didOpen", params)
}

/// 프레임 하나를 표준 입력에 씀.
fn write_frame(stdin: &mut ChildStdin, frame: &str) -> Result<(), &'static str> {
    stdin
        .write_all(frame.as_bytes())
        .and_then(|()| stdin.flush())
        .map_err(|_| "server_start_failed")
}

/// 파일 경로를 `file:` 주소로 바꿈. 역슬래시는 슬래시로 통일.
pub(super) fn path_to_uri(path: &std::path::Path) -> String {
    let display = path.display().to_string().replace('\\', "/");
    if display.starts_with('/') {
        format!("file://{display}")
    } else {
        format!("file:///{display}")
    }
}
