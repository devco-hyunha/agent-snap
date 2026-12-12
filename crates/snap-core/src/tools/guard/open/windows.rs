//! Windows 재파점 비추적 열기·자리 동일 확인.

use std::fs::File;
use std::fs::Metadata;
use std::fs::OpenOptions;
use std::os::windows::fs::MetadataExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::path::PathBuf;

use same_file::Handle;

/// 재파점을 따라가지 않고 여는 플래그 (`FILE_FLAG_OPEN_REPARSE_POINT`).
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// 재파점 속성 비트.
const WINDOWS_FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;

/// 재파점을 따라가지 않는 열기 옵션을 붙임.
pub(super) fn link_free_options(options: &mut OpenOptions) {
    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
}

/// 연 파일이 재파점인지 속성으로 확인.
#[must_use]
pub(super) fn opened_is_reparse_point(file: &File) -> bool {
    file.metadata()
        .is_ok_and(|meta| meta.file_attributes() & WINDOWS_FILE_ATTRIBUTE_REPARSE_POINT != 0)
}

/// 연 파일과 요구한 자리가 같은 대상인지 표식으로 비교.
///
/// 요청 자리는 재파점을 따라가지 않고 다시 열어 핸들 표식을 맞춤.
#[must_use]
pub(super) fn opened_location_matches(
    opened: &File,
    target: &Path,
    opened_meta: &Metadata,
    target_meta: &Metadata,
) -> bool {
    if !opened_meta.is_file() || !target_meta.is_file() || target_meta.is_symlink() {
        return false;
    }
    let opened_reparse = opened_meta.file_attributes() & WINDOWS_FILE_ATTRIBUTE_REPARSE_POINT != 0;
    let target_reparse = target_meta.file_attributes() & WINDOWS_FILE_ATTRIBUTE_REPARSE_POINT != 0;
    if opened_reparse || target_reparse {
        return false;
    }
    let Ok(opened_clone) = opened.try_clone() else {
        return false;
    };
    let Ok(opened_id) = Handle::from_file(opened_clone) else {
        return false;
    };
    let mut options = OpenOptions::new();
    options.read(true);
    link_free_options(&mut options);
    let Ok(probe) = options.open(target) else {
        return false;
    };
    if opened_is_reparse_point(&probe) {
        return false;
    }
    let Ok(target_id) = Handle::from_file(probe) else {
        return false;
    };
    opened_id == target_id
}

/// 심볼릭 링크를 따라간 실제 경로. `\\?\` 접두만 제거.
pub(super) fn canonicalize_path(path: &Path) -> Option<PathBuf> {
    let resolved = std::fs::canonicalize(path).ok()?;
    let text = resolved.to_string_lossy();
    let trimmed = text
        .strip_prefix(r"\\?\")
        .or_else(|| text.strip_prefix(r"\\.\"))
        .unwrap_or(&text);
    Some(PathBuf::from(trimmed))
}

/// 경로 이름 비교. Windows는 대소문자를 가리지 않음.
#[must_use]
pub(super) fn names_match(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}
