//! 유닉스 링크 비추적 열기·자리 표식 비교.

use std::fs::File;
use std::fs::Metadata;
use std::fs::OpenOptions;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::path::PathBuf;

/// 링크 열기를 실패로 만드는 표준 플래그.
const UNIX_O_NOFOLLOW: i32 = 0o400_000;

/// 링크를 따라가지 않는 열기 옵션을 붙임.
pub(super) fn link_free_options(options: &mut OpenOptions) {
    options.custom_flags(UNIX_O_NOFOLLOW);
}

/// 연 파일이 링크 자리인지 확인. 유닉스는 열기 자체가 거절되므로 항상 거짓.
#[must_use]
pub(super) fn opened_is_reparse_point(_file: &File) -> bool {
    false
}

/// 연 파일과 요구한 자리가 같은 대상인지 장치·번호로 비교.
#[must_use]
pub(super) fn opened_location_matches(
    _opened: &File,
    _target: &Path,
    opened_meta: &Metadata,
    target_meta: &Metadata,
) -> bool {
    opened_meta.dev() == target_meta.dev() && opened_meta.ino() == target_meta.ino()
}

/// 심볼릭 링크를 따라간 실제 경로.
pub(super) fn canonicalize_path(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

/// 경로 이름 비교. 유닉스는 문자 그대로.
#[must_use]
pub(super) fn names_match(left: &str, right: &str) -> bool {
    left == right
}
