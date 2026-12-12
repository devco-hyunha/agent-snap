//! 심볼 이름 치환. 이름 노드 위치를 트리에서 읽고 그 자리만 바꿈.

use std::path::Path;

use crate::tools::symbol::parser::languages::cached_language;
use crate::tools::symbol::parser::languages::language_of_path;
use crate::tools::symbol::parser::scan::find_reference_points;
use crate::tools::symbol::parser::scan::parse_tree;

/// 파일에서 심볼 이름 노드를 찾아 새 이름으로 바꾼 텍스트. 못 찾으면 없음.
#[must_use]
pub fn rename_in_text(path: &Path, text: &str, symbol: &str, new_name: &str) -> Option<String> {
    let language = language_of_path(path).and_then(cached_language)?;
    let tree = parse_tree(text, language)?;
    let points = find_reference_points(&tree, text, symbol);
    if points.is_empty() {
        return None;
    }
    let mut edited = text.to_owned();
    // 뒤 위치부터 고쳐야 앞 치환이 뒤 오프셋을 밀지 않음.
    let mut sorted = points;
    sorted.sort_by_key(|point| (point.row, point.column));
    for point in sorted.into_iter().rev() {
        let start = offset_of(edited.as_str(), point.row, point.column)?;
        let end = start + symbol.len();
        edited.replace_range(start..end, new_name);
    }
    Some(edited)
}

/// 줄·글자 위치로 본문 오프셋을 계산함. 범위를 넘으면 없음.
fn offset_of(text: &str, row: usize, column: usize) -> Option<usize> {
    let mut offset = 0usize;
    for (index, line) in text.split('\n').enumerate() {
        if index == row {
            return offset.checked_add(column.min(line.len()));
        }
        offset += line.len() + 1;
    }
    None
}
