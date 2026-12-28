//! 파일 도구가 다루면 안 되는 비밀 파일 이름 확인.
//! `snap.jsonc`·`credentials.jsonc`·`.env` 계열을 한곳 정본으로 검사.

use std::path::Path;

use crate::consts::guard::BLOCKED_FILE_NAMES;
use crate::consts::guard::BLOCKED_NAME_PREFIX;

/// 경로 이름이 차단 파일 이름인지 확인.
///
/// 사용자 설정 폴더·작업 폴더 둘 다 같은 이름 규칙으로 대소문자 구분 없이 거름.
#[must_use]
pub fn is_blocked_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    BLOCKED_FILE_NAMES
        .iter()
        .any(|blocked| blocked.eq_ignore_ascii_case(&lower))
        || lower.starts_with(BLOCKED_NAME_PREFIX)
}
