//! 임시 상태 문서 저장. 경계 시점에만 부르고, 파일과 실제가 다르면 실제 우선.

use std::path::Path;

use crate::locale::session::IO_FAILED;
use crate::session::state::state_body::state_markdown;
use crate::session::state::state_path::state_file_in;
use crate::session::state::state_types::SessionState;

/// 임시 상태 문서를 파일에 씀. 폴더가 없으면 함께 만듦.
pub fn write_state(working_dir: &Path, state: &SessionState) -> Result<(), SessionStateError> {
    let path = state_file_in(working_dir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, state_markdown(state))?;
    Ok(())
}

/// 임시 상태 문서를 읽어 비밀 가림을 적용한 참고 본문 반환(없으면 없음).
#[must_use]
pub fn read_state(working_dir: &Path) -> Option<String> {
    let path = state_file_in(working_dir);
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(crate::session::redact_text(trimmed))
}

/// 임시 상태 문서 저장 실패. 값 대신 이유만 밝힘.
/// 원인 오류(`source`)는 Debug에만 남기고 Display에는 싣지 않음(같은 도메인 `session/store.rs` 관례).
#[derive(Debug, thiserror::Error)]
#[error("{IO_FAILED}")]
pub struct SessionStateError {
    /// 파일 동작 실패 원인. 로그·진단용.
    #[from]
    pub source: std::io::Error,
}
