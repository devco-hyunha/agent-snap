//! 세션 저장. 세션 파일에 턴 기록을 jsonl로 한 줄씩 덧붙임.
//! 저장하지 않는 것: base_url, 키, 토큰 원문.

use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use crate::consts::session::SESSION_ARCHIVE_DIR_NAME;
use crate::consts::session::SESSION_DIR_NAME;
use crate::consts::session::SESSION_FILE_EXT;
use crate::locale::session::IO_FAILED;
use crate::locale::session::JSON_FAILED;
use crate::session::record::StoredTurn;

/// 작업 폴더 아래 세션 폴더 경로. `<working_dir>/.snap/sessions`.
pub fn session_dir_in(working_dir: &Path) -> PathBuf {
    working_dir.join(SESSION_DIR_NAME)
}

/// 세션 하나 파일 경로. `<working_dir>/.snap/sessions/<session_id>.jsonl`.
pub fn session_file_in(working_dir: &Path, session_id: &str) -> PathBuf {
    session_dir_in(working_dir).join(format!("{session_id}.{SESSION_FILE_EXT}"))
}

/// 새 세션 파일을 만듦(빈 파일). 폴더가 없으면 함께 만듦. 이미 있으면 그대로 둠.
pub fn create_session_file(working_dir: &Path, session_id: &str) -> Result<(), SessionStoreError> {
    let path = session_file_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    Ok(())
}

/// 세션 메타데이터 파일 경로. `<working_dir>/.snap/sessions/<session_id>.meta.json`.
pub fn session_meta_in(working_dir: &Path, session_id: &str) -> PathBuf {
    session_dir_in(working_dir).join(format!("{session_id}.meta.json"))
}

/// 아카이브 폴더 경로. 기록은 남기고 세션 파일을 여기로 옮김(영구 삭제하지 않음).
pub fn session_archive_dir(working_dir: &Path) -> PathBuf {
    working_dir.join(SESSION_ARCHIVE_DIR_NAME)
}

/// 세션 이름 한 칸을 메타데이터 파일에 씀. 파일이 없으면 새로 만듦.
pub fn write_session_name(
    working_dir: &Path,
    session_id: &str,
    name: &str,
) -> Result<(), SessionStoreError> {
    let path = session_meta_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string(&SessionMeta {
        name: name.to_owned(),
    })?;
    std::fs::write(path, json)?;
    Ok(())
}

/// 메타데이터 파일에서 세션 이름을 읽음. 파일이 없거나 형식이 다르면 없음.
#[must_use]
pub fn read_session_name(working_dir: &Path, session_id: &str) -> Option<String> {
    let path = session_meta_in(working_dir, session_id);
    let raw = std::fs::read_to_string(path).ok()?;
    let meta: SessionMeta = serde_json::from_str(&raw).ok()?;
    if meta.name.is_empty() {
        None
    } else {
        Some(meta.name)
    }
}

/// 세션 파일과 메타데이터를 아카이브 폴더로 옮김. 이미 있으면 새 이름으로 덮어 씀.
pub fn archive_session(working_dir: &Path, session_id: &str) -> Result<(), SessionStoreError> {
    let archive_dir = session_archive_dir(working_dir);
    std::fs::create_dir_all(&archive_dir)?;
    let source = session_file_in(working_dir, session_id);
    if source.is_file() {
        std::fs::rename(
            &source,
            archive_dir.join(format!("{session_id}.{SESSION_FILE_EXT}")),
        )?;
    }
    let meta = session_meta_in(working_dir, session_id);
    if meta.is_file() {
        std::fs::rename(&meta, archive_dir.join(format!("{session_id}.meta.json")))?;
    }
    Ok(())
}

/// 메타데이터 한 건. 이름 한 칸만 담음.
#[derive(serde::Serialize, serde::Deserialize)]
struct SessionMeta {
    /// 세션 이름.
    name: String,
}

/// 턴 기록 한 건을 세션 파일 끝에 한 줄로 덧붙임. 폴더가 없으면 함께 만듦.
pub fn append_turn(
    working_dir: &Path,
    session_id: &str,
    turn: &StoredTurn,
) -> Result<(), SessionStoreError> {
    let path = session_file_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    let line = serde_json::to_string(turn)?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// 세션 저장 실패. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum SessionStoreError {
    /// 파일을 읽거나 쓰지 못함.
    #[error("{IO_FAILED}")]
    Io {
        /// 파일 동작 실패 원인.
        #[from]
        source: io::Error,
    },

    /// 턴 기록을 json로 바꾸지 못함.
    #[error("{JSON_FAILED}")]
    Json(#[from] serde_json::Error),
}
