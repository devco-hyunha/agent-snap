//! 프로젝트 폴더 재귀 파일 목록 수집. 빠른 열기(`Ctrl+P`)·`@파일`·`+ 컨텍스트` 검색용.

use std::path::Path;

use crate::consts::server::FILES_RECURSIVE_MAX_ENTRIES;
use crate::consts::server::FILES_RECURSIVE_SKIP_DIRS;
use crate::server::files::types::FileEntryView;
use crate::tools::guard::is_blocked_file;

/// 프로젝트 루트 아래 파일을 재귀로 수집해 정렬된 상대 경로 목록으로 반환.
#[must_use]
pub fn list_recursive_files(root: &Path) -> Vec<FileEntryView> {
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<FileEntryView>) {
    if out.len() >= FILES_RECURSIVE_MAX_ENTRIES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= FILES_RECURSIVE_MAX_ENTRIES {
            break;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if ft.is_dir() {
            if !FILES_RECURSIVE_SKIP_DIRS.contains(&name_str) {
                walk(root, &path, out);
            }
            continue;
        }
        if !ft.is_file() || is_blocked_file(&path) {
            continue;
        }
        if let Ok(rel) = path.strip_prefix(root) {
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if !rel_str.is_empty() {
                out.push(FileEntryView {
                    name: rel_str,
                    is_dir: false,
                });
            }
        }
    }
}
