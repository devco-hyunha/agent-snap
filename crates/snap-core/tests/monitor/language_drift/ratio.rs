//! 언어 이탈 감시 비율 시험. 측정 자체(짧은 줄·대문자 보정, 기준·이탈 문자 수)를 확인한다.

use snap_core::monitor::scan_ratio;

/// 4어 이하 짧은 줄은 기준 문자로 세지 않는다.
#[test]
fn skips_short_lines() {
    let ratio = scan_ratio("가 나 다 라\n한국어 문장은 한글로만 이루어져 있어야 이탈이 없다");
    assert_eq!(ratio.measured, 22, "첫 줄(4어) 제외 후 한글 문자 수");
    assert_eq!(ratio.outside, 0, "이탈 없음");
}

/// 경계 확인: 정확히 4어인 줄과 5어인 줄의 제외 여부를 가른다.
#[test]
fn skips_lines_with_exactly_four_words() {
    let four_words = scan_ratio("가 나 다 라");
    assert_eq!(four_words.measured, 0, "정확히 4어 줄은 비율에서 빠짐");
    let five_words = scan_ratio("가 나 다 라 마");
    assert_eq!(five_words.measured, 5, "5어 줄은 기준에 들어감");
}

/// 4어 이상 줄의 대문자는 기준 문자로 세지 않는다.
#[test]
fn skips_uppercase() {
    let ratio = scan_ratio("MONDAY 화요일에 이어 쓰는 문장은 한글로만 이루어져 있어야 한다");
    assert_eq!(ratio.measured, 24, "대문자 제외, 한글만 기준");
    assert_eq!(ratio.outside, 0, "이탈 없음");
}

/// 한글 체계 밖 문자를 이탈로 센다.
#[test]
fn counts_outside_chars() {
    let ratio = scan_ratio("한국어 문장에 漢字가 섞이면 이탈 문자로 센다");
    assert!(ratio.outside > 0, "한자는 이탈로 센다");
}

/// 어 경계가 없는 줄도 어 수 기준을 통과하지 못하면 제외한다.
#[test]
fn measures_line_without_word_breaks() {
    let ratio = scan_ratio("한국어로 이어 쓴 공백 없는 짧은 줄은 제외한다");
    // 위 문장은 공백이 5개라 6어이고, 제외 대상이 아니므로 전체를 잰다.
    assert_eq!(ratio.outside, 0, "한글만 있어 이탈 없음");
    assert!(ratio.measured > 0, "4어 이상 줄은 기준에 들어감");
    let no_break = scan_ratio("한국어로쓴공백없는긴한글문장입니다");
    assert_eq!(no_break.measured, 0, "어 경계 없는 줄은 1어라 제외");
}
