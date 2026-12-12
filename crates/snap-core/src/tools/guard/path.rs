//! 작업 폴더 경계 확인. 경로가 작업 폴더 안에 남는지 판정.
//! `..`·절대 경로·심볼릭 링크를 함께 확인.

use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

/// 작업 폴더에 붙인 경로가 작업 폴더 밖을 가리키는지 확인.
///
/// `resolved`는 `working_dir`에 붙인 경로. `..`가 있으면 거부. 심볼릭 링크는 따라간 끝으로 판정.
#[must_use]
pub fn outside_working_dir(working_dir: &Path, resolved: &Path) -> bool {
    if has_parent_component(resolved) {
        return true;
    }
    let Some(base) = real_path(working_dir) else {
        return true;
    };
    let Some(ancestor) = nearest_existing_ancestor(resolved) else {
        return true;
    };
    let Some(real_ancestor) = real_path(&ancestor) else {
        return true;
    };
    !real_ancestor.starts_with(base.as_path())
}

/// 경로에 `..` 항목이 있는지 확인.
fn has_parent_component(path: &Path) -> bool {
    path.components()
        .any(|component| matches!(component, Component::ParentDir))
}

/// 경로에서 실제로 존재하는 가장 가까운 조상까지 잘라냄. 경로가 없으면 없음.
fn nearest_existing_ancestor(path: &Path) -> Option<PathBuf> {
    let mut current = path.to_path_buf();
    loop {
        if current.exists() {
            return Some(current);
        }
        if !current.pop() {
            return None;
        }
    }
}

/// 심볼릭 링크를 따라간 실제 경로. 읽기 실패면 없음.
fn real_path(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}
