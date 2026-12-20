//! 언어 이탈 스캔. 서술 문장의 문자 체계 비율을 순수 함수로 재는 자리.
//! 보정: 4어 이하 짧은 줄·대문자·숫자는 기준 문자로 세지 않는다(fastText LID 관행).

use crate::consts::monitor::LANGUAGE_DRIFT_MIN_WORDS;
use crate::monitor::language_drift::scripts::is_measured;
use crate::monitor::language_drift::scripts::is_target_script;
use crate::monitor::language_drift::types::DriftRatio;

/// 본문에서 문자 체계 비율을 재는 자리. 짧은 줄·대문자는 비율에서 제외.
#[must_use]
pub fn scan_ratio(text: &str) -> DriftRatio {
    let mut measured = 0;
    let mut outside = 0;
    for line in text.lines() {
        // 4어 이하 짧은 줄은 문맥이 없어 비율에서 제외.
        if is_short_line(line) {
            continue;
        }
        for ch in line.chars().filter(|ch| is_measured(*ch)) {
            measured += 1;
            if !is_target_script(ch) {
                outside += 1;
            }
        }
    }
    DriftRatio { measured, outside }
}

/// 짧은 줄인지 확인. 어 수 기준에 못 미치면 비율에서 뺀다(어 경계가 없는 줄도 대상).
fn is_short_line(line: &str) -> bool {
    word_count(line) <= LANGUAGE_DRIFT_MIN_WORDS
}

/// 줄의 어 수. 공백으로 나눈 낱개 개수.
fn word_count(line: &str) -> usize {
    line.split_whitespace().count()
}
