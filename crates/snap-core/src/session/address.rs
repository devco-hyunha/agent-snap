//! 세션 지목 해석. `--session <id>`·`--project <경로>` 결과로 쓸 세션 ID를 정함.
//! 접근 범위는 지정한 프로젝트 폴더 아래 `.snap/sessions/`만. 그 밖 경로는 거부.

use std::path::Path;

use crate::consts::monitor::AUDIT_FILE_EXT;
use crate::consts::session::SESSION_FILE_EXT;
use crate::consts::session::SIDE_THREAD_SUFFIX;
use crate::locale::session::SESSION_ID_NOT_FOUND;
use crate::locale::session::SESSION_OUT_OF_SCOPE;
use crate::session::store::read_session_name;
use crate::session::store::session_dir_in;

/// 세션 지목 해석 결과. 이어 갈 세션 ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddressResult {
    /// 이어 갈 세션 ID.
    pub session_id: String,
}

/// 세션 ID를 지목으로 확정함. 폴더 아래 `.snap/sessions/`의 세션 파일 목록에
/// 있는 ID만 허용하고, 그 밖 ID는 거부(목록을 보여 주고 고르게 하는 판단은 호출부).
pub fn address_session(
    project_dir: &Path,
    session_id: &str,
) -> Result<AddressResult, AddressError> {
    let id = session_id.trim();
    let has_separator = id.chars().any(|c| c == '/' || c == '\\');
    if id.is_empty() || has_separator || id == ".." || id.contains("..") {
        return Err(AddressError::OutOfScope);
    }
    if session_exists(project_dir, id) {
        return Ok(AddressResult {
            session_id: id.to_owned(),
        });
    }
    Err(AddressError::NotFound)
}

/// 프로젝트 폴더 아래 세션 목록. `.snap/sessions/` 안 jsonl 파일의 세션 ID만 모음.
/// D103 계약대로 식별자만 싣는다(표시 이름은 클라이언트가 따로 조회). 폴더가 없으면 빈 목록.
#[must_use]
pub fn list_sessions(project_dir: &Path) -> Vec<String> {
    let dir = session_dir_in(project_dir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| session_id_of(&entry.path()))
        .collect();
    ids.sort();
    ids
}

/// 목록에 싣는 한 줄 이름. 메타데이터 이름이 있으면 그 이름, 없으면 세션 ID.
/// D103: 표시 이름은 클라이언트가 따로 조회하므로 지금은 호출부가 없음.
#[must_use]
#[allow(dead_code)]
pub fn session_label(project_dir: &Path, session_id: &str) -> String {
    read_session_name(project_dir, session_id).unwrap_or_else(|| session_id.to_owned())
}

/// 지정 프로젝트가 실제로 세션 저장 폴더를 품고 있는지 확인함.
/// 지정 폴더 밖(저장 폴더가 아님)이면 거부.
pub fn check_project_dir(project_dir: &Path) -> Result<(), AddressError> {
    if session_dir_in(project_dir).is_dir() {
        Ok(())
    } else {
        Err(AddressError::OutOfScope)
    }
}

/// 지정한 ID가 폴더 안 세션 파일에 있는지. 경로는 항상 세션 폴더 아래로만 계산함.
fn session_exists(project_dir: &Path, session_id: &str) -> bool {
    let path = session_dir_in(project_dir).join(format!("{session_id}.jsonl"));
    path.is_file()
}

/// 파일 경로에서 세션 ID(`.jsonl` 앞부분)를 뽑음. 확장자가 다르면 없음.
/// 감사 기록 파일(`<세션 ID>.audit.jsonl`)과 사이드 스레드 파일(`<세션 ID>-side.jsonl`)은
/// 세션으로 나열되지 않게 제외함.
fn session_id_of(path: &Path) -> Option<String> {
    let is_jsonl = path.extension().is_some_and(|ext| ext == SESSION_FILE_EXT);
    if !is_jsonl {
        return None;
    }
    let audit_suffix = format!(".{AUDIT_FILE_EXT}");
    let is_audit = path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().ends_with(&audit_suffix));
    if is_audit {
        return None;
    }
    let side_suffix = format!("{SIDE_THREAD_SUFFIX}.{SESSION_FILE_EXT}");
    let is_side = path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().ends_with(&side_suffix));
    if is_side {
        return None;
    }
    let stem = path.file_stem()?.to_string_lossy().to_string();
    if stem.is_empty() {
        return None;
    }
    Some(stem)
}

/// 세션 지목 실패. 값 대신 이유만 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum AddressError {
    /// 지정한 프로젝트 폴더 아래 세션이 아니어서 거부.
    #[error("{SESSION_OUT_OF_SCOPE}")]
    OutOfScope,

    /// 지정한 ID가 세션 목록에 없음.
    #[error("{SESSION_ID_NOT_FOUND}")]
    NotFound,
}
