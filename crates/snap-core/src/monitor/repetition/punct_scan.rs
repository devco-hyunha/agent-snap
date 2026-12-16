//! 짧은 구분자 반복 스캔. 공백·구두점 묶음 반복을 순수 함수로 찾는다.
//! 짧은 구분자 반복은 DRY가 놓치는 자리라 문자 반복과 따로 본다(2610.24715).

use crate::consts::monitor::REPETITION_PUNCTUATION_MIN_COUNT;
use crate::monitor::repetition::normalize::table_of;
use crate::monitor::repetition::types::RepetitionCandidate;
use crate::monitor::repetition::window::{longest_unit_width, repeat_count};

/// 본문에서 짧은 구분자(공백·구두점) 반복 후보를 찾는다.
#[must_use]
pub fn scan_punctuation_repeats(text: &str) -> Vec<RepetitionCandidate> {
    let table = table_of(text);
    let mut candidates = Vec::new();
    let mut index = 0usize;
    while index < table.len() {
        // 구분자가 아닌 자리는 후보가 안 된다.
        if !is_punctuation(table.glyph_at(index)) {
            index += 1;
            continue;
        }
        let Some(width) = longest_unit_width(&table, index) else {
            index += 1;
            continue;
        };
        let count = repeat_count(&table, index, width);
        // 구분자는 묶음이 이어진 횟수로 판정한다.
        if count >= REPETITION_PUNCTUATION_MIN_COUNT {
            let last = index + count * width - 1;
            candidates.push(RepetitionCandidate {
                start: table.pos_of(index),
                end: table.pos_of(last) + 1,
                unit: table.slice(index, index + width),
                count,
                length: count,
            });
        }
        index += count * width;
    }
    candidates
}

/// 짧은 구분자 문자인지 확인. 공백과 영숫자가 아닌 문자를 함께 본다.
fn is_punctuation(glyph: char) -> bool {
    glyph.is_whitespace() || !glyph.is_alphanumeric()
}
