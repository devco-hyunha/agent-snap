//! 사이드 채팅 스레드 저장. 메인 세션 파일과 분리해 메시지 한 건당 jsonl 한 줄로 저장.

use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::session::SESSION_FILE_EXT;
use crate::consts::session::SIDE_THREAD_SUFFIX;
use crate::locale::session::IO_FAILED;
use crate::locale::session::JSON_FAILED;
use crate::server::side::types::SideMessage;
use crate::session::session_dir_in;

/// 사이드 채팅 파일 경로. `<세션 폴더>/<세션 ID>-side.jsonl`.
pub fn side_file_in(working_dir: &Path, session_id: &str) -> PathBuf {
    session_dir_in(working_dir).join(format!(
        "{session_id}{SIDE_THREAD_SUFFIX}.{SESSION_FILE_EXT}"
    ))
}

/// 사이드 파일 끝에 메시지 한 건을 한 줄로 덧붙임. 폴더가 없으면 함께 만듦.
pub fn append_side_message(
    working_dir: &Path,
    session_id: &str,
    message: &SideMessage,
) -> Result<(), SideStoreError> {
    let path = side_file_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    let line = serde_json::to_string(message)?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// 사이드 파일의 메시지를 순서대로 모두 읽음. 파일이 없거나 해독 안 되는 줄은 건너뜀.
#[must_use]
pub fn read_side_messages(working_dir: &Path, session_id: &str) -> Vec<SideMessage> {
    let path = side_file_in(working_dir, session_id);
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    raw.lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// 사이드 파일 읽기·쓰기 실패. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum SideStoreError {
    /// 파일을 읽거나 쓰지 못함.
    #[error("{IO_FAILED}")]
    Io {
        /// 파일 동작 실패 원인.
        #[from]
        source: io::Error,
    },

    /// 메시지를 json로 바꾸지 못함.
    #[error("{JSON_FAILED}")]
    Json(#[from] serde_json::Error),
}
