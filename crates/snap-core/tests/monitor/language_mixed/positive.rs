//! 언어 혼합 감시 양성 시험. 한자·가나가 든 문장에서 감지를 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 한자 문장이면 구간과 함께 감지.
#[test]
fn detects_hanzi_in_sentence() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "이 부분은 漢字로 적힌 표제어다");
    assert_eq!(hit.map(|span| span.2), Some("漢字".to_owned()));
}

/// 가나 문장이면 구간과 함께 감지.
#[test]
fn detects_kana_in_sentence() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "참고 자료에 ひらがな 표기가 있다");
    assert_eq!(hit.map(|span| span.2), Some("ひらがな".to_owned()));
}

/// 배선 감시체 시험이 쓰는 표식(한자)도 감지.
#[test]
fn detects_the_wiring_test_mark() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "한자 漢字");
    assert_eq!(hit.map(|span| span.2), Some("漢字".to_owned()));
}

/// 감지 구간 위치가 원문 문자 위치와 같음.
#[test]
fn reports_span_positions() {
    let mut monitor = monitor();
    let (start, end, text) = first_hit(&mut monitor, "가나다 日本語 마다").expect("감지함");
    let chars: Vec<char> = "가나다 日本語 마다".chars().collect();
    assert_eq!(&chars[start..end], &['日', '本', '語']);
    assert_eq!(text, "日本語");
}
