//! 목록·검색 도구가 쓰는 보행 골격. 보행자 만들기와 제외 확인.
//! ripgrep 자동 필터는 검색 도구 쪽. 목록 도구는 같은 보행자.

use std::path::Path;

use ignore::WalkBuilder;

use crate::consts::search::EXCLUDED_DIRS;
use crate::tools::guard::secret::is_blocked_file;

/// 목록·검색이 쓰는 보행자. `.git`·`target`·차단 파일·숨김을 거르고 `.gitignore`를 존중.
pub(crate) fn walker(root: &Path) -> WalkBuilder {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(true)
        .filter_entry(|entry| !is_excluded(entry.path()));
    builder
}

/// 시작 경로 이름이 고정 제외 폴더 이름인지, 파일 도구 차단 파일인지 확인.
#[must_use]
fn is_excluded(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    let Some(name) = name else {
        return false;
    };
    EXCLUDED_DIRS.contains(&name) || is_blocked_file(path)
}

/// 시작 폴더를 뺀 상대 경로. 기준 밖이면 원경로.
pub(crate) fn relative<'a>(root: &Path, path: &'a Path) -> &'a Path {
    path.strip_prefix(root).unwrap_or(path)
}
