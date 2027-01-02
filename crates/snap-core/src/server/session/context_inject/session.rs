//! `@session` 컨텍스트 주입기. 지정 프로젝트 폴더 범위 검증과 `check_scope` 경로 탈출 차단.

use std::path::Path;
use std::path::PathBuf;

use crate::server::session::guard::check_scope;
use crate::session::redact_text;
use crate::session::resume_session;

/// 프로젝트 폴더 범위와 `check_scope` 검증을 통과한 지정 세션의 최근 턴 발췌.
#[must_use]
pub(super) fn inject_session(
    working_dir: &Path,
    session_id: &str,
    project: Option<&str>,
) -> Option<String> {
    let target_dir = match project.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => {
            let p = PathBuf::from(raw);
            if !p.is_dir() {
                return None;
            }
            p
        }
        None => working_dir.to_path_buf(),
    };
    check_scope(&target_dir, session_id).ok()?;
    let resumed = resume_session(&target_dir, session_id).ok()?;
    let recent: Vec<String> = resumed
        .turns
        .iter()
        .rev()
        .take(3)
        .rev()
        .map(|t| {
            format!(
                "Q: {}\nA: {}",
                redact_text(&t.input),
                redact_text(&t.output)
            )
        })
        .collect();
    if recent.is_empty() {
        return None;
    }
    Some(format!(
        "### Context session: {session_id}\n{}",
        recent.join("\n---\n")
    ))
}
