//! `@diff`·`@symbol`(tree-sitter + 워크스페이스 탐색)·`@terminal` 컨텍스트 주입기.

use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use crate::consts::server::CONTEXT_FILE_MAX_BYTES;
use crate::server::files::guard::resolve_project_path;
use crate::session::redact_text;
use crate::tools::guard::is_blocked_file;
use crate::tools::symbol::search::tree::search_symbol;

/// 워크스페이스 심볼 스캔 최대 파일 수.
const SYMBOL_SCAN_MAX_FILES: usize = 60;

/// `@diff`: 프로젝트 git 변경사항 발췌(경로 필터 선택).
#[must_use]
pub(super) fn inject_diff(working_dir: &Path, path: Option<&str>) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("diff").arg("--no-color").current_dir(working_dir);
    if let Some(rel) = path.map(str::trim).filter(|s| !s.is_empty()) {
        let resolved = resolve_project_path(working_dir, rel)?;
        if is_blocked_file(&resolved) {
            return None;
        }
        cmd.arg("--").arg(rel);
    }
    let output = cmd.output().ok()?;
    let raw = String::from_utf8_lossy(&output.stdout);
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let safe = redact_text(clip_bytes(trimmed, CONTEXT_FILE_MAX_BYTES));
    Some(format!("### Context diff\n```diff\n{safe}\n```"))
}

/// `@symbol`: tree-sitter 심볼 정의 탐색(`path` 생략 시 워크스페이스 탐색 지원).
#[must_use]
pub(super) fn inject_symbol(working_dir: &Path, query: &str, path: Option<&str>) -> Option<String> {
    let needle = query.trim();
    if needle.is_empty() {
        return None;
    }
    let targets = collect_symbol_targets(working_dir, path)?;
    let mut hits = Vec::new();
    for file in targets {
        let outcome = search_symbol(&file, needle, None);
        for hit in outcome.hits {
            let rel = file.strip_prefix(working_dir).unwrap_or(&file);
            hits.push(format!(
                "{}:{} {} {}",
                rel.display(),
                hit.start_line,
                hit.kind,
                hit.name
            ));
            if hits.len() >= 20 {
                break;
            }
        }
        if hits.len() >= 20 {
            break;
        }
    }
    if hits.is_empty() {
        return None;
    }
    let safe = redact_text(&hits.join("\n"));
    Some(format!("### Context symbol: {needle}\n```\n{safe}\n```"))
}

/// 심볼 탐색 대상 파일 목록 수집(단일 파일 또는 워크스페이스 최대 60건).
fn collect_symbol_targets(working_dir: &Path, path: Option<&str>) -> Option<Vec<PathBuf>> {
    if let Some(rel) = path.map(str::trim).filter(|s| !s.is_empty()) {
        let resolved = resolve_project_path(working_dir, rel)?;
        if !resolved.is_file() || is_blocked_file(&resolved) {
            return None;
        }
        return Some(vec![resolved]);
    }
    let mut files = Vec::new();
    walk_code_files(working_dir, &mut files);
    (!files.is_empty()).then_some(files)
}

/// 워크스페이스 내 코드 파일 수집(`.git`·`target`·비밀 파일 제외).
fn walk_code_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if out.len() >= SYMBOL_SCAN_MAX_FILES {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.filter_map(Result::ok) {
        if out.len() >= SYMBOL_SCAN_MAX_FILES {
            break;
        }
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if matches!(
            name,
            ".git" | "target" | "node_modules" | ".snap" | ".local"
        ) || is_blocked_file(&path)
        {
            continue;
        }
        if path.is_dir() {
            walk_code_files(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

/// `@terminal`: 클라이언트가 전달한 터미널 출력 스냅샷 꼬리 발췌.
#[must_use]
pub(super) fn inject_terminal(snapshot: Option<&str>, tail_lines: Option<usize>) -> Option<String> {
    let raw = snapshot?.trim();
    if raw.is_empty() {
        return None;
    }
    let limit = tail_lines.unwrap_or(80).clamp(1, 300);
    let lines: Vec<&str> = raw.lines().collect();
    let start = lines.len().saturating_sub(limit);
    let body = lines[start..].join("\n");
    let safe = redact_text(clip_bytes(&body, CONTEXT_FILE_MAX_BYTES));
    Some(format!("### Context terminal\n```\n{safe}\n```"))
}

/// UTF-8 문자 경계에 맞춰 바이트 상한 절단.
fn clip_bytes(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
