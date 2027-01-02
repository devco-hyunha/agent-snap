//! 워크스페이스 경로 정규화·비교 유틸(로직 분리).

use std::path::Path;
use std::path::PathBuf;

/// 경로를 정규화하고 Windows 확장 접두사(`\\?\`)를 제거.
pub fn normalize_dir(path: &Path) -> PathBuf {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw = resolved.display().to_string();
    match raw.strip_prefix(r"\\?\") {
        Some(trimmed) => PathBuf::from(trimmed),
        None => resolved,
    }
}

/// 두 경로가 같은 폴더를 가리키는지 비교(Windows 대소문자 무시).
pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    } else {
        a == b
    }
}
