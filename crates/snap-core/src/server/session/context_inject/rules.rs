//! `@rules` 컨텍스트 주입기. 프로젝트 규칙 파일(`.snap/rules`·`AGENTS.md`) 안전 읽기.

use std::path::Path;

use crate::consts::server::CONTEXT_FILE_MAX_BYTES;
use crate::server::files::guard::resolve_project_path;
use crate::session::redact_text;
use crate::tools::guard::is_blocked_file;

/// 프로젝트 규칙 파일 발췌 생성.
#[must_use]
pub(super) fn inject_rules(working_dir: &Path, path: Option<&str>) -> Option<String> {
    let rel = path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("AGENTS.md");
    let resolved = resolve_project_path(working_dir, rel)?;
    if !resolved.is_file() || is_blocked_file(&resolved) {
        return None;
    }
    let bytes = std::fs::read(&resolved).ok()?;
    let slice = &bytes[..bytes.len().min(CONTEXT_FILE_MAX_BYTES)];
    let safe = redact_text(&String::from_utf8_lossy(slice));
    Some(format!(
        "### Context rules: {rel}\n```markdown\n{safe}\n```"
    ))
}
