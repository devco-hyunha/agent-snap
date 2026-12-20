//! 글자 반복 스캔. 이어진 문자 반복을 순수 함수로 찾는 자리.

use crate::consts::monitor::REPETITION_MIN_COUNT;
use crate::monitor::repetition::normalize::table_of;
use crate::monitor::repetition::types::RepetitionCandidate;
use crate::monitor::repetition::window::{longest_unit_width, repeat_count};

/// 본문에서 이어진 문자 반복 후보를 찾는 자리.
#[must_use]
pub fn scan_char_repeats(text: &str) -> Vec<RepetitionCandidate> {
    let table = table_of(text);
    let mut candidates = Vec::new();
    let mut index = 0usize;
    while index < table.len() {
        // 공백은 반복이 끊긴 자리라 단위 후보에서 제외.
        if table.glyph_at(index).is_whitespace() {
            index += 1;
            continue;
        }
        // 반복 총 글자 수가 가장 큰 단위를 먼저 봐야 "aaaa"가 "aa" 두 번으로 갈라지지 않음.
        let Some(width) = longest_unit_width(&table, index) else {
            index += 1;
            continue;
        };
        let count = repeat_count(&table, index, width);
        // 이어진 횟수가 아니라 이어진 글자 수로 판정.
        let run_len = count * width;
        let last = index + run_len - 1;
        if run_len >= REPETITION_MIN_COUNT {
            candidates.push(RepetitionCandidate {
                start: table.pos_of(index),
                end: table.pos_of(last) + 1,
                unit: table.slice(index, index + width),
                count: run_len,
                length: run_len,
            });
        }
        index += run_len;
    }
    candidates
}
