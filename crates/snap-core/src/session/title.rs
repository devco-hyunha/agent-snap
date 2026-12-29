//! 세션 자동 제목 생성 및 조회. 수동 이름이 없으면 첫 턴 입력 앞부분을 제목으로 씀.

use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::path::Path;

use crate::consts::session::SESSION_AUTO_TITLE_MAX_CHARS;
use crate::session::store::read_session_name;
use crate::session::store::session_file_in;

/// 사용자 입력 첫 줄에서 짧은 자동 제목을 뽑음. 빈 입력이면 없음.
#[must_use]
pub fn auto_title_from_input(input: &str) -> Option<String> {
    let first_line = input.lines().map(str::trim).find(|line| !line.is_empty())?;
    let collapsed: String = first_line.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return None;
    }
    let mut chars = collapsed.chars();
    let prefix: String = chars.by_ref().take(SESSION_AUTO_TITLE_MAX_CHARS).collect();
    if chars.next().is_some() {
        Some(format!("{prefix}…"))
    } else {
        Some(prefix)
    }
}

/// 세션 표시 제목 조회. 수동 저장 이름 우선, 없으면 첫 턴 입력에서 자동 추출.
#[must_use]
pub fn resolve_session_title(working_dir: &Path, session_id: &str) -> Option<String> {
    if let Some(manual) = read_session_name(working_dir, session_id) {
        return Some(manual);
    }
    let file = File::open(session_file_in(working_dir, session_id)).ok()?;
    let reader = BufReader::new(file);
    for line in reader.lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };
        if let Some(input) = value.get("input").and_then(serde_json::Value::as_str)
            && let Some(title) = auto_title_from_input(input)
        {
            return Some(title);
        }
    }
    None
}
