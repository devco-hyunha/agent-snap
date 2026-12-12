//! 파일 도구가 모델에 넘기는 실패·성공 문구 조립.

use std::path::Path;

use crate::consts::arguments::PATH_KEY;
use crate::locale::checkpoint::CHECKPOINT_RESTORE_DONE;
use crate::locale::checkpoint::CHECKPOINT_RESTORE_FAILED;
use crate::locale::file::FILE_EDIT_DONE;
use crate::locale::file::FILE_EMPTY_ARGUMENT;
use crate::locale::file::FILE_INVALID_NUMBER;
use crate::locale::file::FILE_MISSING_ARGUMENT;
use crate::locale::file::FILE_WRITE_CREATED;
use crate::locale::file::FILE_WRITE_FAILED;
use crate::locale::file::FILE_WRITE_PARTIAL_HINT;
use crate::locale::file::FILE_WRITE_REPLACED;
use crate::tools::ToolOutcome;
use crate::tools::failure;

/// path 인자 결손 실패. 인자 이름만 밝힘.
pub fn missing_path_failure() -> ToolOutcome {
    failure(format!("{FILE_MISSING_ARGUMENT}: {PATH_KEY}"))
}

/// 파일 쓰기 실패. 경로 표시만 밝힘.
pub fn write_failure(path: &Path) -> ToolOutcome {
    failure(format!("{FILE_WRITE_FAILED}: {}", path.display()))
}

/// 숫자 인자 형식 오류 결과. 인자 이름만 밝힘.
pub fn invalid_number_failure(key: &str) -> ToolOutcome {
    failure(format!("{FILE_INVALID_NUMBER}: {key}"))
}

/// 필수 인자 결손 결과. 인자 이름만 밝힘.
pub fn missing_argument_failure(key: &str) -> ToolOutcome {
    failure(format!("{FILE_MISSING_ARGUMENT}: {key}"))
}

/// 빈 인자 값 실패. 인자 이름만 밝힘.
pub fn empty_argument_failure(key: &str) -> ToolOutcome {
    failure(format!("{FILE_EMPTY_ARGUMENT}: {key}"))
}

/// 쓰기 성공 안내. 파일 표시와 생성·기존 여부에 쓰는 문구를 붙임.
pub fn write_success_text(path: &Path, created: bool) -> String {
    let state = if created {
        FILE_WRITE_CREATED
    } else {
        FILE_WRITE_REPLACED
    };
    format!("{}: {state}\n{FILE_WRITE_PARTIAL_HINT}", path.display())
}

/// 편집 성공 안내. 파일 표시와 바꿨음을 밝힘.
pub fn edit_success_text(path: &Path) -> String {
    format!("{}: {FILE_EDIT_DONE}", path.display())
}

/// 체크포인트 되돌리기 성공 문구.
pub fn checkpoint_restore_done() -> String {
    CHECKPOINT_RESTORE_DONE.to_owned()
}

/// 체크포인트 되돌리기 실패 문구.
pub fn checkpoint_restore_failed() -> String {
    CHECKPOINT_RESTORE_FAILED.to_owned()
}
