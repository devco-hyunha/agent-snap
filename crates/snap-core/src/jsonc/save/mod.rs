//! 원자 저장. 임시 파일을 원본 폴더에 쓰고 원본과 교체.
pub(crate) mod error;

use std::cell::Cell;
use std::fs::create_dir_all;
use std::io::Write as _;
use std::path::Path;

use crate::jsonc::save::error::SaveError;

thread_local! {
    /// 시험이 디스크 반영 실패를 켜는 스위치. 스레드마다 기본은 끔.
    static FORCE_SYNC_FAIL: Cell<bool> = const { Cell::new(false) };
}

/// 시험용 디스크 반영 실패 스위치를 바꿈.
pub fn set_force_sync_fail(value: bool) {
    FORCE_SYNC_FAIL.with(|flag| flag.set(value));
}

/// 텍스트 원자 저장. 폴더가 없으면 만들고 원본 폴더에 임시 파일을 쓴 뒤 교체.
/// 교체 실패 시 임시 파일만 사라짐: 원본은 그대로. copy 대체 경로 없음.
pub fn write_text_atomic(path: &Path, text: &str) -> Result<(), SaveError> {
    // 파일 이름만 있는 경로는 저장할 폴더가 없음: 거절로 처리.
    let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    else {
        return Err(SaveError::NoFolder {
            path: path.display().to_string(),
        });
    };
    create_folder(folder)?;
    write_temp_then_replace(path, folder, text)
}

/// 설정 폴더 생성. 이미 있으면 그대로 둠.
fn create_folder(folder: &Path) -> Result<(), SaveError> {
    if folder.is_dir() {
        return Ok(());
    }
    create_dir_all(folder).map_err(|_| SaveError::CreateFolder {
        path: folder.display().to_string(),
    })
}

/// 임시 파일에 쓰고 디스크 반영 뒤 원본과 교체. 교체 실패 시 임시 파일은 드롭으로 정리됨.
fn write_temp_then_replace(path: &Path, folder: &Path, text: &str) -> Result<(), SaveError> {
    let folder_display = || folder.display().to_string();
    let mut temp = tempfile::NamedTempFile::new_in(folder).map_err(|_| SaveError::CreateTemp {
        path: folder_display(),
    })?;
    let write_result = temp.write_all(text.as_bytes()).and_then(|()| temp.flush());
    write_result.map_err(|_| SaveError::WriteTemp {
        path: folder_display(),
    })?;
    // 교체 전에 디스크에 반영. persist만으로는 반영을 보장하지 않음.
    if FORCE_SYNC_FAIL.with(Cell::get) {
        return Err(SaveError::SyncTemp {
            path: folder_display(),
        });
    }
    temp.as_file().sync_all().map_err(|_| SaveError::SyncTemp {
        path: folder_display(),
    })?;
    temp.persist(path).map_err(|_| SaveError::Replace {
        path: path.display().to_string(),
    })?;
    Ok(())
}
