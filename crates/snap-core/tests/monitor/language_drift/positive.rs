//! 언어 이탈 감시 양성 시험. 이탈 문자가 임계값을 넘기는 문장에서 감지를 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 한글 없는 긴 문장이면 감지한다.
#[test]
fn detects_text_without_hangul() {
    let mut monitor = monitor();
    let text =
        "This sentence has no hangul at all, so the drift monitor should detect it as an outlier.";
    let hit = first_hit(&mut monitor, text);
    assert!(hit.is_some(), "한글 없는 긴 문장은 감지해야 함");
}

/// 대문자·숫자를 빼도 남은 한글 없는 본문이 절반을 넘으면 감지한다.
#[test]
fn detects_lowercase_foreign_text() {
    let mut monitor = monitor();
    let text = "the quick brown fox jumps over the lazy dog and then keeps going in english";
    let hit = first_hit(&mut monitor, text);
    assert!(hit.is_some(), "영문 소문자 긴 문장은 감지해야 함");
}

/// 비율 값이 기준 문자 수와 이탈 문자 수로 보고된다.
#[test]
fn reports_ratio_counts() {
    let mut monitor = monitor();
    // 이탈 0이면 감지 없으므로, 이탈이 많은 문장으로 확인한다.
    let text = "english words only here, no hangul at all in this line of english text";
    let (measured, outside) = first_hit(&mut monitor, text).expect("감지함");
    assert_eq!(outside, measured, "한글이 없으면 이탈 = 기준");
}
