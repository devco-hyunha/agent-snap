//! 글자 반복 스캔 도우미. 정규화 글자 표에서 단위 폭과 반복 횟수를 재는 순수 함수만 담는 파일.

use crate::monitor::repetition::normalize::GlyphTable;

/// 자리에서 반복되는 단위 폭을 찾는 자리. 없는 폭은 없음.
/// 후보 단위 중 반복 총 글자 수가 가장 큰 폭을 고름. 그래야 "aaaa"가 "aa" 두 번으로 갈라지지 않음.
#[must_use]
pub(crate) fn longest_unit_width(table: &GlyphTable, index: usize) -> Option<usize> {
    let longest = table.len().checked_sub(index + 1)?;
    (1..=longest)
        .rev()
        .filter(|&width| unit_repeats(table, index, width))
        .max_by_key(|&width| repeat_count(table, index, width) * width)
}

/// 자리에서 폭 단위 글자가 한 번 이상 더 이어지는지 확인.
fn unit_repeats(table: &GlyphTable, index: usize, width: usize) -> bool {
    let next_end = index + width * 2;
    if next_end > table.len() {
        return false;
    }
    same_run(table, index, index + width, width)
}

/// 같은 글자 묶음이 끝까지 이어진 횟수. 반복이 없으면 1회.
#[must_use]
pub(crate) fn repeat_count(table: &GlyphTable, index: usize, width: usize) -> usize {
    let mut count = 1usize;
    let mut next = index + width;
    while next + width <= table.len() && same_run(table, index, next, width) {
        count += 1;
        next += width;
    }
    count
}

/// 두 자리의 같은 폭 글자 묶음이 같은지 확인.
fn same_run(table: &GlyphTable, left: usize, right: usize, width: usize) -> bool {
    (0..width).all(|offset| table.glyph_at(left + offset) == table.glyph_at(right + offset))
}
