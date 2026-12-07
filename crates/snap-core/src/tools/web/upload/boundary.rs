//! 업로드 파일 경로 검사. `write_file`과 같은 경로 검사와 차단 규칙을 씀.

use std::path::PathBuf;

use serde_json::Value;

use crate::locale::guard::GUARD_GIT_WRITE;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_git_path;

/// 업로드할 파일 경로를 검사까지 거른 경로로 읽음.
///
/// 경계 밖·차단 파일·`.git` 경로는 그 사유를 담은 결과로 돌려줌.
pub fn guarded_upload_path(
    context: &ToolContext<'_>,
    arguments: &Value,
) -> Result<PathBuf, ToolOutcome> {
    let path = guarded_path(context, arguments)?;
    if is_git_path(&path) {
        return Err(crate::tools::failure(GUARD_GIT_WRITE.to_owned()));
    }
    Ok(path)
}
