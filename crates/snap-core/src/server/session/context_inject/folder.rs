//! `@folder` 컨텍스트 주입기. 깊이·항목 상한 내 디렉터리 트리 요약.

use std::path::Path;
use std::path::PathBuf;

use crate::server::files::guard::resolve_project_path;
use crate::tools::guard::is_blocked_file;

/// 폴더 트리 나열 최대 항목 수.
const FOLDER_MAX_ENTRIES: usize = 120;

/// 폴더 트리 최대 탐색 깊이.
const FOLDER_MAX_DEPTH: usize = 3;

/// 프로젝트 경계 안에서 깊이·항목 상한을 지켜 트리 요약 생성.
#[must_use]
pub(super) fn inject_folder(working_dir: &Path, raw_path: &str) -> Option<String> {
    let trimmed = raw_path.trim();
    let target = if trimmed.is_empty() || trimmed == "." {
        working_dir.to_path_buf()
    } else {
        resolve_project_path(working_dir, trimmed)?
    };
    if !target.is_dir() {
        return None;
    }
    let mut entries = Vec::new();
    collect_tree(&target, &target, 0, &mut entries);
    if entries.is_empty() {
        return None;
    }
    Some(format!(
        "### Context folder: {raw_path}\n```\n{}\n```",
        entries.join("\n")
    ))
}

/// 깊이·항목 상한 내 디렉터리 항목 수집(`.git`·비밀 파일 제외).
fn collect_tree(root: &Path, cur: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > FOLDER_MAX_DEPTH || out.len() >= FOLDER_MAX_ENTRIES {
        return;
    }
    let Ok(rd) = std::fs::read_dir(cur) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if out.len() >= FOLDER_MAX_ENTRIES {
            break;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(name, ".git" | "target" | "node_modules") || is_blocked_file(&path) {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let suffix = if path.is_dir() { "/" } else { "" };
        out.push(format!("{}{suffix}", rel.display()));
        if path.is_dir() {
            collect_tree(root, &path, depth + 1, out);
        }
    }
}
