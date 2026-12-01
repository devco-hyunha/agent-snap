//! 파일 도구 경로 검사 창구.
//! 경로 인자를 읽고 작업 폴더 경계·차단 파일을 한 번에 확인.

use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;

use crate::locale::guard::GUARD_OUTSIDE_WORKING;
use crate::locale::guard::GUARD_SECRET_FILE;
use crate::tools::ToolContext;
use crate::tools::guard::path::outside_working_dir;
use crate::tools::guard::secret::is_blocked_file;
use crate::tools::result::ToolOutcome;
use crate::tools::support::arguments::resolve_path;
use crate::tools::support::arguments::search_root;
use crate::tools::support::texts::missing_path_failure;

/// 파일 경로 인자를 검사까지 거른 경로로 읽음.
///
/// 검사에 걸리면 그 사유를 담은 결과로 돌려줌.
pub fn guarded_path(context: &ToolContext<'_>, arguments: &Value) -> Result<PathBuf, ToolOutcome> {
    let Some(path) = resolve_path(context, arguments) else {
        return Err(missing_path_failure());
    };
    reject(context, &path).map_or(Ok(path), Err)
}

/// 목록·검색 시작 폴더를 검사까지 거른 경로로 읽음.
///
/// `path` 인자가 없으면 작업 폴더를 그대로 씀.
pub fn guarded_root(context: &ToolContext<'_>, arguments: &Value) -> Result<PathBuf, ToolOutcome> {
    let path = search_root(context, arguments);
    reject(context, &path).map_or(Ok(path), Err)
}

/// 경로가 파일 도구에서 금지인지 확인. 사유가 없으면 없음.
///
/// 안내에는 경로 표시를 넣지 않음.
fn reject(context: &ToolContext<'_>, path: &Path) -> Option<ToolOutcome> {
    let secret = is_blocked_file(path) && is_under_guarded_folder(context, path);
    if !outside_working_dir(context.working_dir, path) && !secret {
        return None;
    }
    let reason = if secret {
        GUARD_SECRET_FILE
    } else {
        GUARD_OUTSIDE_WORKING
    };
    Some(crate::tools::failure(reason.to_owned()))
}

/// 경로가 사용자 설정 폴더나 작업 폴더(하위 포함) 아래에 있는지 확인.
fn is_under_guarded_folder(context: &ToolContext<'_>, path: &Path) -> bool {
    path.starts_with(context.config_dir) || path.starts_with(context.working_dir)
}
