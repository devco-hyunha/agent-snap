//! 실시간 감사 기록 쓰기. 단계·도구 호출·상태 변화를 세션 폴더 아래 감사 파일에 한 줄로 덧붙인다.
//! 경로 정본은 코어 `session`(세션 폴더), 가리기 정본은 `session::redact`(비밀 없는 기본 가리기).
//! 세션 로그(`session/log.rs`·`monitor`의 `SessionEventLog`)는 감지·교정 결과만 남기므로
//! 감사 파일은 그 경로와 겹치지 않는 별도 파일로 둔다.

use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::monitor::AUDIT_FILE_EXT;
use crate::locale::monitor::AUDIT_WRITE_FAILED;
use crate::session::RecordRedactor;

/// 감사 기록 파일 경로. `<working_dir>/.snap/sessions/<session_id>.audit.jsonl`.
#[must_use]
pub fn audit_file_in(working_dir: &Path, session_id: &str) -> PathBuf {
    crate::session::session_dir_in(working_dir).join(format!("{session_id}.{AUDIT_FILE_EXT}"))
}

/// 한 줄을 파일 끝에 덧붙인다. 폴더가 없으면 함께 만든다. 세션 파일과 확장자가 겹치지 않는다.
/// 쓰기 실패는 이유를 담아 돌려주고 표시 경로는 막지 않는다(호출부가 실패를 삼킴).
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

/// 감사 기록 쓰기 실패. 값 대신 이유만 밝힌다.
#[derive(Debug, thiserror::Error)]
pub enum AuditError {
    /// 감사 기록을 파일에 남기지 못함.
    #[error("{AUDIT_WRITE_FAILED}")]
    WriteFailed,
}
