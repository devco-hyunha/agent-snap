//! interrupt로 멈춘 지점 표시 파일. 세션 폴더 아래 `interrupted.json` 한 개만 다루고, 세션은 닫지 않음.
//! 표시가 있으면 그 세션은 interrupt로 멈춘 것으로 보고 이어 갈 때 기준점으로 씀.

use std::io;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::session::INTERRUPT_MARK_FILE_EXT;
use crate::locale::session::IO_FAILED;
use crate::session::store::session_dir_in;

/// interrupt 표시 파일 경로. `<working_dir>/.snap/sessions/<session_id>.interrupted.json`.
#[must_use]
pub fn interrupt_mark_in(working_dir: &Path, session_id: &str) -> PathBuf {
    session_dir_in(working_dir).join(format!("{session_id}.{INTERRUPT_MARK_FILE_EXT}"))
}

/// interrupt 표시 파일을 씀. 폴더가 없으면 함께 만듦. 이미 있어도 같은 내용으로 덮음.
pub fn write_interrupt_mark(
    working_dir: &Path,
    session_id: &str,
) -> Result<(), InterruptMarkError> {
    let path = interrupt_mark_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, MARK_BODY)?;
    Ok(())
}

/// interrupt 표시 파일 내용. 멈춤 종류만 담고 값·경로 원문은 싣지 않음.
const MARK_BODY: &str = "{\n  \"interrupted\": true\n}\n";

/// interrupt 표시 저장 실패. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
#[error("{IO_FAILED}")]
pub struct InterruptMarkError {
    /// 파일 동작 실패 원인. 로그·진단용.
    #[from]
    pub source: io::Error,
}
