//! 심볼 정의 블록 교체. 정의 위치를 찾아 새 본문으로 통째 바꿈.

use std::path::Path;

use crate::tools::symbol::parser::languages::cached_language;
use crate::tools::symbol::parser::languages::language_of_path;
use crate::tools::symbol::parser::scan::DefinitionHit;
use crate::tools::symbol::parser::scan::find_definitions;
use crate::tools::symbol::parser::scan::parse_tree;

/// 심볼 정의 블록 하나를 새 본문으로 바꾼 텍스트. 못 찾으면 없음.
///
/// 교체는 정의 시작줄부터 끝줄까지 통째 교체다. 블록 밖 코드는 건드리지 않음.
#[must_use]
pub fn replace_definition(
    path: &Path,
    text: &str,
    symbol: &str,
    replacement: &str,
) -> Option<String> {
    let language = language_of_path(path).and_then(cached_language)?;
    let tree = parse_tree(text, language)?;
    let hit = find_definitions(&tree, text, symbol, None).pop()?;
    replace_lines(text, &hit, replacement)
}

/// 시작줄~끝줄 구간을 새 본문으로 바꿈. 줄 번호는 0부터.
fn replace_lines(text: &str, hit: &DefinitionHit, replacement: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    if hit.end_line >= lines.len() {
        return None;
    }
    let mut rebuilt: Vec<&str> = lines[..hit.start_line].to_vec();
    rebuilt.push(replacement);
    rebuilt.extend_from_slice(&lines[hit.end_line + 1..]);
    Some(rebuilt.join("\n"))
}
