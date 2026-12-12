//! `edit_file` 치환 한 번 판정. 일치 0건·다건이면 실패 사유.

use crate::locale::file::FILE_EDIT_MULTIPLE;
use crate::locale::file::FILE_EDIT_NOT_FOUND;
use crate::tools::ToolOutcome;
use crate::tools::failure;

/// `old_string`을 정확히 한 번만 바꾼 본문. 일치가 하나가 아니면 없음.
/// 빈 값은 `execute`에서 먼저 거름.
pub(super) fn replace_once(text: &str, old_string: &str, new_string: &str) -> Option<String> {
    let mut found = text.match_indices(old_string);
    if found.next().is_none() || found.next().is_some() {
        return None;
    }
    Some(text.replacen(old_string, new_string, 1))
}

/// 일치 횟수에 따른 실패 사유. 0건·다건 각각의 이유.
pub(super) fn replace_failure(text: &str, old_string: &str) -> ToolOutcome {
    if text.contains(old_string) {
        return failure(FILE_EDIT_MULTIPLE.to_owned());
    }
    failure(FILE_EDIT_NOT_FOUND.to_owned())
}
