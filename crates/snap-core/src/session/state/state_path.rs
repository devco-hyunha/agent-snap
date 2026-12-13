//! 임시 상태 문서 경로 조립. `.snap/` 아래 프로젝트별 단일 파일(결정 72).

use std::path::Path;
use std::path::PathBuf;

use crate::consts::session::SNAP_DIR_NAME;
use crate::consts::session::STATE_FILE_NAME;

/// 임시 상태 문서 경로. `<working_dir>/.snap/state.md`.
#[must_use]
pub fn state_file_in(working_dir: &Path) -> PathBuf {
    working_dir.join(SNAP_DIR_NAME).join(STATE_FILE_NAME)
}
