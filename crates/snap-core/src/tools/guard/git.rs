//! `.git` 경로 칸 확인. 쓰기·편집 도구가 거부할 때만 씀.

use std::ffi::OsStr;
use std::path::Component;
use std::path::Path;

/// 경로 칸에 `.git`이 있으면 참. 대소문자는 가리지 않음.
#[must_use]
pub fn is_git_path(path: &Path) -> bool {
    path.components().any(|component| match component {
        Component::Normal(name) => is_git_component(name),
        _ => false,
    })
}

/// 한 칸 이름이 `.git`인지 대소문자 없이 확인.
fn is_git_component(name: &OsStr) -> bool {
    name.to_string_lossy().eq_ignore_ascii_case(".git")
}
