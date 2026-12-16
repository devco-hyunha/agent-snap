//! 글자 반복 감시 양성 시험. 반복 종류별(접미·글자·구분자) 문장에서 감지를 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 한 글자가 이어지는 문장이면 감지한다.
#[test]
fn detects_char_run() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "이 문장은aaaa로 끝난다");
    assert!(hit.is_some(), "한 글자 4연속은 감지해야 함");
}

/// 접미(짧은 단위)가 이어지는 문장이면 감지한다.
#[test]
fn detects_suffix_repeat() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "감시기ab감시기ab가 이어진다");
    assert!(hit.is_some(), "2글자 단위 반복은 감지해야 함");
}

/// 짧은 구분자 반복이면 감지한다.
#[test]
fn detects_punctuation_repeat() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "끝난 뒤 표가 ... ... ... 로 닫힌다");
    assert!(hit.is_some(), "구분자 묶음 반복은 감지해야 함");
}

/// 감지 구간 위치가 원문 문자 위치와 맞다.
#[test]
fn reports_span_positions() {
    let mut monitor = monitor();
    let text = "문장중간aaaa나옴";
    let (start, end, unit, count) = first_hit(&mut monitor, text).expect("감지함");
    let chars: Vec<char> = text.chars().collect();
    assert_eq!(&chars[start..end], &['a', 'a', 'a', 'a']);
    assert_eq!(unit, "a");
    assert_eq!(count, 4);
}
