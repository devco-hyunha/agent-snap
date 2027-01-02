//! 프로젝트 파일 쓰기(`mtime` 충돌 검사)·생성·이름변경·삭제 도메인 로직.
//! 모든 경로는 `resolve_project_path`로 경계·비밀 파일·`.git`을 차단함.

use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::jsonc::write_text_atomic;
use crate::server::files::guard::resolve_project_path;
use crate::server::files::ops_types::FileOpError;

/// 파일 수정 시각을 UNIX 밀리초로 반환.
#[must_use]
pub fn file_mtime_ms(path: &Path) -> Option<u64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    let dur = modified.duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(dur.as_millis()).ok()
}

/// 기존 또는 신규 파일에 내용을 원자 저장(`expected_mtime_ms` 불일치 시 충돌 반환).
pub fn write_project_file(
    project_dir: &Path,
    rel_path: &str,
    content: &str,
    expected_mtime_ms: Option<u64>,
) -> Result<u64, FileOpError> {
    let target = resolve_project_path(project_dir, rel_path).ok_or(FileOpError::Forbidden)?;
    if target.is_dir() {
        return Err(FileOpError::Forbidden);
    }
    if let Some(expected) = expected_mtime_ms
        && let Some(actual) = file_mtime_ms(&target)
        && actual != expected
    {
        return Err(FileOpError::Conflict);
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|_| FileOpError::IoFailed)?;
    }
    write_text_atomic(&target, content).map_err(|_| FileOpError::IoFailed)?;
    Ok(file_mtime_ms(&target).unwrap_or(0))
}

/// 프로젝트 폴더 안에 빈 파일 또는 디렉터리 생성.
pub fn create_project_entry(
    project_dir: &Path,
    rel_path: &str,
    is_dir: bool,
) -> Result<(), FileOpError> {
    let target = resolve_project_path(project_dir, rel_path).ok_or(FileOpError::Forbidden)?;
    if target.exists() {
        return Err(FileOpError::Conflict);
    }
    if is_dir {
        std::fs::create_dir_all(&target).map_err(|_| FileOpError::IoFailed)?;
    } else {
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|_| FileOpError::IoFailed)?;
        }
        write_text_atomic(&target, "").map_err(|_| FileOpError::IoFailed)?;
    }
    Ok(())
}

/// 프로젝트 폴더 안 파일·폴더 이름 변경.
pub fn rename_project_entry(
    project_dir: &Path,
    from_rel: &str,
    to_rel: &str,
) -> Result<(), FileOpError> {
    let from = resolve_project_path(project_dir, from_rel).ok_or(FileOpError::Forbidden)?;
    let to = resolve_project_path(project_dir, to_rel).ok_or(FileOpError::Forbidden)?;
    if !from.exists() {
        return Err(FileOpError::NotFound);
    }
    if to.exists() {
        return Err(FileOpError::Conflict);
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|_| FileOpError::IoFailed)?;
    }
    std::fs::rename(from, to).map_err(|_| FileOpError::IoFailed)
}

/// 프로젝트 폴더 안 파일 또는 디렉터리 삭제.
pub fn delete_project_entry(project_dir: &Path, rel_path: &str) -> Result<(), FileOpError> {
    let target = resolve_project_path(project_dir, rel_path).ok_or(FileOpError::Forbidden)?;
    if !target.exists() {
        return Err(FileOpError::NotFound);
    }
    if target.is_dir() {
        std::fs::remove_dir_all(target).map_err(|_| FileOpError::IoFailed)
    } else {
        std::fs::remove_file(target).map_err(|_| FileOpError::IoFailed)
    }
}
