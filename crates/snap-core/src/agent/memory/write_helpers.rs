//! 메모리 파일명 검증·`MEMORY.md` 색인 갱신·`AGENTS.md` 중복 경고 보조.

use std::path::Path;

use crate::agent::memory::paths::index_file_in;

/// 경로 탈출 없는 단순 메모리 파일명 여부 검증.
#[must_use]
pub fn is_safe_memory_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && name != "MEMORY.md"
}

/// `MEMORY.md` 색인에서 동일 항목을 갱신하거나 추가.
pub fn upsert_memory_index(memory_dir: &Path, name: &str, summary: &str) {
    let idx_path = index_file_in(memory_dir);
    let prefix = format!("- `{name}`:");
    let existing = std::fs::read_to_string(&idx_path).unwrap_or_default();
    let mut lines: Vec<String> = existing
        .lines()
        .filter(|line| !line.trim_start().starts_with(&prefix))
        .map(ToOwned::to_owned)
        .collect();
    lines.push(format!("{prefix} {}", summary.trim()));
    let _ = std::fs::write(idx_path, lines.join("\n") + "\n");
}

/// `MEMORY.md` 색인에서 지정 항목 제거.
pub fn remove_memory_index(memory_dir: &Path, name: &str) {
    let idx_path = index_file_in(memory_dir);
    if let Ok(existing) = std::fs::read_to_string(&idx_path) {
        let prefix = format!("- `{name}`:");
        let remaining: Vec<&str> = existing
            .lines()
            .filter(|line| !line.trim_start().starts_with(&prefix))
            .collect();
        let _ = std::fs::write(idx_path, remaining.join("\n") + "\n");
    }
}

/// `AGENTS.md`에 동일 요약 문구가 있으면 중복 경고 반환.
#[must_use]
pub fn agents_overlap_warning(working_dir: &Path, summary: &str) -> &'static str {
    let needle = summary.trim();
    if needle.len() < 8 {
        return "";
    }
    let agents_path = working_dir.join("AGENTS.md");
    if let Ok(raw) = std::fs::read_to_string(agents_path)
        && raw.contains(needle)
    {
        return " (경고: AGENTS.md 내용과 중복됨)";
    }
    ""
}
