//! 심볼릭 링크 탈출 판정. 링크가 작업 폴더 밖으로 나가는지 확인.

use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

use super::canonicalize_path;
use super::names_match;

/// 심볼릭 링크가 작업 폴더 밖으로 나가는지 확인.
///
/// 없는 경로 앞 쓰기도 잡으려고 가장 깊은 조상까지 표준화하고 남은 이름을 붙임.
/// 표준화 실패는 열 자리를 확정할 수 없어 밖으로 봄.
#[must_use]
pub(super) fn escapes_symlink(working_dir: &Path, path: &Path) -> bool {
    let root = resolve_root(working_dir);
    if path == root.as_path() {
        return false;
    }
    let Some(resolved) = resolve_prefix(path) else {
        return true;
    };
    if resolved == root {
        return false;
    }
    !below_working_dir(&resolved, &root)
}

/// 작업 폴더 기준을 OS가 따라간 자리로 맞춤.
pub(super) fn resolve_root(working_dir: &Path) -> PathBuf {
    let normalized = normalize_path(working_dir);
    if std::fs::symlink_metadata(&normalized).is_ok() {
        return canonicalize_path(&normalized).unwrap_or(normalized);
    }
    normalized
}

/// 경로의 가장 깊은 조상까지 표준화하고 남은 이름을 붙임.
fn resolve_prefix(path: &Path) -> Option<PathBuf> {
    let deepest_existing = path
        .ancestors()
        .find(|ancestor| std::fs::symlink_metadata(ancestor).is_ok())?;
    let canonical = canonicalize_path(deepest_existing)?;
    let tail = path.strip_prefix(deepest_existing).ok()?;
    Some(canonical.join(tail))
}

/// 경로가 작업 폴더 아래에 있는지 확인. 작업 폴더 자기자리는 아래가 아님.
pub(super) fn below_working_dir(candidate: &Path, root: &Path) -> bool {
    let candidate_parts: Vec<Component<'_>> = candidate.components().collect();
    let root_parts: Vec<Component<'_>> = root.components().collect();
    if candidate_parts.len() <= root_parts.len() {
        return false;
    }
    candidate_parts[..root_parts.len()]
        .iter()
        .zip(&root_parts)
        .all(|(left, right)| same_component(left, right))
}

/// `.`을 없애고 `..`는 앞 이름을 없애는 정규화.
fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(name) => out.push(name),
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
        }
    }
    out
}

/// 경로 구성 항목 하나를 OS 관례로 비교.
fn same_component(left: &Component<'_>, right: &Component<'_>) -> bool {
    names_match(
        &left.as_os_str().to_string_lossy(),
        &right.as_os_str().to_string_lossy(),
    )
}
