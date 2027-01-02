//! 작업 폴더 기반 선택 컨텍스트(설정 홈 프로젝트별 메모리·지시 파일 색인·상태 문서) 로더.
//! 파일이 없으면 읽기 비용 0으로 `None`을 돌려주고, 있을 때만 비밀 가리기를 거쳐 붙임.

use std::path::Path;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use crate::agent::instruction_index::assemble_index;
use crate::agent::instruction_index::scan_instructions;
use crate::agent::memory::IndexLoad;
use crate::agent::memory::load_index;
use crate::agent::memory::memory_dir_for_project;
use crate::agent::memory::standing_file_in;
use crate::agent::memory::standing_line;
use crate::config::config_dir;
use crate::locale::agent::SYSTEM_INSTRUCTION_INDEX_MARK;
use crate::locale::agent::SYSTEM_MEMORY_MARK;
use crate::session::read_state;
use crate::session::redact_text;

/// 설정 홈 프로젝트별 메모리·지시 파일 색인·임시 상태 문서를 읽어 보조 문맥 조립.
#[must_use]
pub fn load_context_supplement(working_dir: &Path) -> Option<String> {
    let mut sections = Vec::new();
    if let Some(memory) = load_memory_section(working_dir) {
        sections.push(memory);
    }
    if let Some(index) = load_instruction_index_section(working_dir) {
        sections.push(index);
    }
    if let Some(state_doc) = read_state(working_dir) {
        sections.push(format!(
            "## 임시 상태 문서 참고(실제 코드 우선)\n{state_doc}"
        ));
    }
    (!sections.is_empty()).then(|| sections.join("\n\n"))
}

/// 설정 홈 아래 프로젝트별 메모리 폴더에서 `MEMORY.md`와 `standing.md`를 읽음.
fn load_memory_section(working_dir: &Path) -> Option<String> {
    let config_home = config_dir();
    let memory_dir = memory_dir_for_project(&config_home, working_dir);
    if !memory_dir.is_dir() {
        return None;
    }
    let mut parts = Vec::new();
    let loaded = load_index(&memory_dir);
    if let IndexLoad::Present { ref text, .. } = loaded {
        let trimmed = redact_text(text.trim());
        if !trimmed.is_empty() {
            parts.push(trimmed);
        }
        if let Some(notice) = loaded.over_limit_notice() {
            parts.push(notice);
        }
    }
    if let Ok(raw) = std::fs::read_to_string(standing_file_in(&memory_dir)) {
        let lines: Vec<String> = raw.lines().map(ToOwned::to_owned).collect();
        if let Some(line) = standing_line(&lines) {
            parts.push(redact_text(&line));
        }
    }
    (!parts.is_empty()).then(|| format!("{SYSTEM_MEMORY_MARK}\n{}", parts.join("\n")))
}

/// 작업 폴더 아래 지시 파일을 스캔해 색인 행 조립.
fn load_instruction_index_section(working_dir: &Path) -> Option<String> {
    let entries = scan_instructions(working_dir);
    if entries.is_empty() {
        return None;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |span| span.as_secs());
    let assembled = assemble_index(&entries, now);
    let mut parts = Vec::new();
    if !assembled.text.is_empty() {
        parts.push(assembled.text.clone());
    }
    if let Some(notice) = assembled.over_limit_notice() {
        parts.push(notice);
    }
    (!parts.is_empty()).then(|| format!("{SYSTEM_INSTRUCTION_INDEX_MARK}\n{}", parts.join("\n")))
}
