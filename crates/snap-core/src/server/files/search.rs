//! 워크스페이스 전역 텍스트 검색(grep) 도메인 로직.
//! 비밀 파일·`.git`·건너뛸 폴더·바이너리를 제외하고 결과 상한 내에서 매치 수집.

use std::path::Path;

use crate::consts::server::FILES_CONTENT_LIMIT_BYTES;
use crate::consts::server::FILES_RECURSIVE_SKIP_DIRS;
use crate::consts::server::FILES_SEARCH_MAX_MATCHES;
use crate::server::files::guard::has_blocked_component;
use crate::server::files::ops_types::FileSearchMatch;
use crate::server::files::ops_types::FileSearchResponse;

/// 프로젝트 폴더 전체에서 `query` 문자열을 검색해 매치 목록 반환.
#[must_use]
pub fn search_project_files(
    project_dir: &Path,
    query: &str,
    case_sensitive: bool,
) -> FileSearchResponse {
    let needle = query.trim();
    if needle.is_empty() {
        return FileSearchResponse {
            matches: Vec::new(),
            truncated: false,
        };
    }
    let lowered = needle.to_lowercase();
    let mut matches = Vec::new();
    let mut truncated = false;
    walk_search(
        project_dir,
        project_dir,
        needle,
        &lowered,
        case_sensitive,
        &mut matches,
        &mut truncated,
    );
    FileSearchResponse { matches, truncated }
}

fn walk_search(
    root: &Path,
    dir: &Path,
    needle: &str,
    lowered: &str,
    case_sensitive: bool,
    out: &mut Vec<FileSearchMatch>,
    truncated: &mut bool,
) {
    if *truncated {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if *truncated {
            return;
        }
        let path = entry.path();
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        if has_blocked_component(rel) {
            continue;
        }
        if path.is_dir() {
            let skip = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| FILES_RECURSIVE_SKIP_DIRS.contains(&n));
            if !skip {
                walk_search(root, &path, needle, lowered, case_sensitive, out, truncated);
            }
            continue;
        }
        scan_file(&path, rel, needle, lowered, case_sensitive, out, truncated);
    }
}

fn scan_file(
    path: &Path,
    rel: &Path,
    needle: &str,
    lowered: &str,
    case_sensitive: bool,
    out: &mut Vec<FileSearchMatch>,
    truncated: &mut bool,
) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    if meta.len() as usize > FILES_CONTENT_LIMIT_BYTES {
        return;
    }
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    let rel_str = rel.to_string_lossy().replace('\\', "/");
    for (idx, line) in content.lines().enumerate() {
        let matched = if case_sensitive {
            line.contains(needle)
        } else {
            line.to_lowercase().contains(lowered)
        };
        if matched {
            if out.len() >= FILES_SEARCH_MAX_MATCHES {
                *truncated = true;
                return;
            }
            out.push(FileSearchMatch {
                path: rel_str.clone(),
                line: idx + 1,
                text: line.trim().chars().take(160).collect(),
            });
        }
    }
}
