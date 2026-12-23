//! 감사 기록 시험 공용 재료. 감사 기록 자리 만들기, 감사 파일 경로, 행 읽기만 둠.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use snap_core::consts::monitor::AUDIT_FILE_EXT;
use snap_core::server::audit::AuditRecorder;
use snap_core::server::audit::store::audit_file_in;
use snap_core::session::RecordRedactor;

use crate::workspace::Workspace;

/// 감사 기록 자리. 기본 가리기로 만들고 지정 세션 ID로 감.
#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
pub fn recorder_at(ws: &Workspace, session_id: &str) -> Arc<AuditRecorder> {
    Arc::new(AuditRecorder::new(
        ws.dir(),
        session_id,
        Arc::new(RecordRedactor::new()),
    ))
}

/// 세션 ID에 경로 구분이 들어간 값. 감사 파일을 만들 수 없어 쓰기 실패를 일부러 유도할 때 씀.
pub const BLOCKED_SESSION_ID: &str = "bad/name";

/// 감사 파일 경로. 세션 폴더 아래 `<세션 ID>.audit.jsonl`.
#[must_use]
pub fn audit_path(ws: &Workspace, session_id: &str) -> std::path::PathBuf {
    audit_file_in(ws.dir(), session_id)
}

/// 감사 파일 확장자 상수 재수출. 자리 확인 시험에서 씀.
#[must_use]
pub const fn audit_extension() -> &'static str {
    AUDIT_FILE_EXT
}

/// 감사 파일을 읽어 json 행 목록으로 받음. 파일이 없으면 빈 목록.
#[allow(clippy::expect_used)] // 시험 재료 확인. 실패하면 그 자체가 결함이다.
pub fn audit_lines_at(path: &Path) -> Vec<serde_json::Value> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_str(line).expect("test reads an audit line"))
        .collect()
}

/// 감사 파일을 글자 그대로 받음. 파일이 없으면 빈 글자.
#[must_use]
pub fn audit_text(ws: &Workspace, session_id: &str) -> String {
    fs::read_to_string(audit_file_in(ws.dir(), session_id)).unwrap_or_default()
}
