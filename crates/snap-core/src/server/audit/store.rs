//! 실시간 감사 기록 쓰기. 단계·도구 호출·상태 변화를 세션 폴더 아래 감사 파일에 한 줄로 덧붙임.
//! 경로 정본은 코어 `session`(세션 폴더), 가리기 정본은 `session::redact`(비밀 없는 기본 가리기).
//! 감사 파일은 세션 파일 경로와 겹치지 않는 별도 파일로 둠.

use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::monitor::AUDIT_FILE_EXT;
pub use crate::server::audit::types::AuditError;
use crate::session::RecordRedactor;

/// 감사 기록 파일 경로. `<working_dir>/.snap/sessions/<session_id>.audit.jsonl`.
#[must_use]
pub fn audit_file_in(working_dir: &Path, session_id: &str) -> PathBuf {
    crate::session::session_dir_in(working_dir).join(format!("{session_id}.{AUDIT_FILE_EXT}"))
}

/// 한 줄을 파일 끝에 덧붙임. 폴더가 없으면 함께 만듦. 세션 파일과 확장자가 겹치지 않음.
pub fn append_audit_line(
    working_dir: &Path,
    session_id: &str,
    redactor: &RecordRedactor,
    line: &str,
) -> Result<(), AuditError> {
    let path = audit_file_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| AuditError::WriteFailed)?;
    }
    let text = redactor.redact(line);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|_| AuditError::WriteFailed)?;
    writeln!(file, "{text}").map_err(|_| AuditError::WriteFailed)?;
    Ok(())
}
