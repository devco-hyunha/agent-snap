//! 파일 편집 직후 자동 LSP 진단 피드백.
//! 해당 언어 LSP가 설치돼 있으면 3초 타임아웃 안에 Error만 짧게 첨부, 미설치·타임아웃은 무음 건너뜀.

use std::path::Path;
use std::time::Duration;

use crate::consts::symbol::AUTO_DIAGNOSTICS_TIMEOUT_SECONDS;
use crate::tools::symbol::lsp::pool::diagnose_in_session;
use crate::tools::symbol::lsp::pool::shared_pool;
use crate::tools::symbol::parser::languages::language_of_extension;

/// `write_file`·`edit_file` 성공 직후 Error 진단 요약을 반환. 미설치·타임아웃·오류 없음은 `None`.
#[must_use]
pub(crate) fn diagnose_after_edit(session_id: &str, path: &Path, text: &str) -> Option<String> {
    let ext = path.extension()?.to_str()?;
    let language = language_of_extension(&ext.to_ascii_lowercase())?;
    let timeout = Duration::from_secs(AUTO_DIAGNOSTICS_TIMEOUT_SECONDS);
    let hits =
        diagnose_in_session(shared_pool(), session_id, path, text, language, timeout).ok()?;
    let errors: Vec<String> = hits
        .into_iter()
        .filter(|h| h.severity == 1)
        .take(5)
        .map(|h| format!("L{}: {}", h.line, h.message))
        .collect();
    if errors.is_empty() {
        return None;
    }
    Some(format!("[LSP 오류]\n{}", errors.join("\n")))
}
