//! 턴 요청에 첨부된 작업 폴더 파일 컨텍스트를 안전하게 읽어 과제 앞에 주입.

use std::path::Path;

use crate::consts::server::CONTEXT_FILE_MAX_BYTES;
use crate::consts::server::CONTEXT_FILES_MAX_COUNT;
use crate::server::files::guard::resolve_project_path;
use crate::session::redact_text;
use crate::tools::guard::is_blocked_file;

/// 첨부 파일 경로 목록을 검증·읽기 후 과제 본문 앞에 컨텍스트 블록으로 덧붙임.
#[must_use]
pub fn prepend_context_files(working_dir: &Path, task: &str, paths: &[String]) -> String {
    if paths.is_empty() {
        return task.to_owned();
    }
    let mut blocks = Vec::new();
    for raw in paths.iter().take(CONTEXT_FILES_MAX_COUNT) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(resolved) = resolve_project_path(working_dir, trimmed) else {
            continue;
        };
        if !resolved.is_file() || is_blocked_file(&resolved) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&resolved) else {
            continue;
        };
        let slice = &bytes[..bytes.len().min(CONTEXT_FILE_MAX_BYTES)];
        let text = String::from_utf8_lossy(slice);
        let safe = redact_text(&text);
        let note = if bytes.len() > CONTEXT_FILE_MAX_BYTES {
            "\n...(truncated)"
        } else {
            ""
        };
        blocks.push(format!(
            "### Context file: {trimmed}\n```\n{safe}{note}\n```"
        ));
    }
    if blocks.is_empty() {
        return task.to_owned();
    }
    format!("{}\n\n{task}", blocks.join("\n\n"))
}
