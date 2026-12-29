//! 파일 조회 라우트. 토큰 인증과 경로 가드 뒤 대상의 항목 목록이나 파일 내용을 돌려줌.

use std::path::Path;

use crate::consts::server::FILES_AUTH_STATUS;
use crate::consts::server::FILES_NOT_FOUND_STATUS;
use crate::consts::server::FILES_OUT_OF_SCOPE_STATUS;
use crate::consts::server::FILES_READ_FAILED_STATUS;
use crate::server::files::contents::read_capped;
use crate::server::files::guard::resolve_project_path;
use crate::server::files::recursive::list_recursive_files;
use crate::server::files::tree::list_entries;
use crate::server::files::types::FilesQuery;
use crate::server::files::types::FilesResponseBody;
pub use crate::server::files::types::FilesRouteOutcome;
use crate::server::session::guard::check_token;
use crate::server::session::types::RouterContext;

/// 파일 조회 라우트. 토큰 인증과 경로 가드 뒤 대상의 항목 목록이나 파일 내용을 돌려줌.
pub fn files_route(
    context: &RouterContext,
    header_value: Option<&str>,
    project_dir: &Path,
    query: &FilesQuery,
) -> FilesRouteOutcome {
    if check_token(header_value, &context.token).is_err() {
        return FilesRouteOutcome {
            status: FILES_AUTH_STATUS,
            body: None,
        };
    }
    let Some(target) = resolve_project_path(project_dir, &query.path) else {
        return FilesRouteOutcome {
            status: FILES_OUT_OF_SCOPE_STATUS,
            body: None,
        };
    };
    if target.is_dir() {
        let entries = if query.recursive {
            list_recursive_files(&target)
        } else {
            list_entries(&target)
        };
        return FilesRouteOutcome {
            status: 200,
            body: Some(FilesResponseBody {
                path: query.path.clone(),
                entries,
                content: None,
                truncated: false,
            }),
        };
    }
    if !target.exists() {
        return FilesRouteOutcome {
            status: FILES_NOT_FOUND_STATUS,
            body: None,
        };
    }
    let Some(contents) = read_capped(&target) else {
        return FilesRouteOutcome {
            status: FILES_READ_FAILED_STATUS,
            body: None,
        };
    };
    FilesRouteOutcome {
        status: 200,
        body: Some(FilesResponseBody {
            path: query.path.clone(),
            entries: Vec::new(),
            content: Some(contents.text),
            truncated: contents.truncated,
        }),
    }
}
