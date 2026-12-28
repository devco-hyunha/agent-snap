//! 파일 경로 가드. 프로젝트 폴더 안의 상대 경로 요청만 통과시킴.
//! 상위 디렉터리(`..`), 절대 경로, 드라이브 접두 경로, 비밀 파일·`.git` 접근을 모두 거부함.

use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

use crate::tools::guard::is_blocked_file;

/// 프로젝트 폴더 아래 상대 경로를 실제 경로로 바꿈. 이탈·차단 시도는 없음.
pub fn resolve_project_path(project_dir: &Path, rel_path: &str) -> Option<PathBuf> {
    let relative = Path::new(rel_path);
    if relative.is_absolute() {
        return None;
    }
    if relative.components().any(|part| {
        matches!(
            part,
            Component::ParentDir | Component::Prefix(_) | Component::RootDir
        )
    }) {
        return None;
    }
    if has_blocked_component(relative) {
        return None;
    }
    let joined = project_dir.join(relative);
    // 대상이 존재하면 심볼릭 링크 뒤 실제 경로가 프로젝트 폴더 안이고 차단 대상이 아닌지 다시 확인.
    if let Ok(real) = joined.canonicalize() {
        let base = project_dir.canonicalize().ok()?;
        let stripped = real.strip_prefix(&base).ok()?;
        if has_blocked_component(stripped) {
            return None;
        }
        return Some(real);
    }
    Some(joined)
}

/// 상대 경로 구성 요소 중 `.git` 또는 차단 비밀 파일 이름이 있는지 확인.
pub fn has_blocked_component(relative: &Path) -> bool {
    relative.components().any(|part| {
        let Component::Normal(name) = part else {
            return false;
        };
        let is_git = name
            .to_str()
            .is_some_and(|s| s.eq_ignore_ascii_case(".git"));
        is_git || is_blocked_file(Path::new(name))
    })
}
