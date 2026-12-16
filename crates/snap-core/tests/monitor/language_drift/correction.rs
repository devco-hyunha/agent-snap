//! 언어 이탈 감시 보정 시험. 짧은 줄·대문자 제외 규칙을 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 4어 이하 짧은 줄은 비율에서 빼므로 감지하지 않는다.
#[test]
fn ignores_short_lines() {
    let mut monitor = monitor();
    let text = "これは\nいいです\n天気です\nよろしくお願いします";
    assert_eq!(first_hit(&mut monitor, text), None, "짧은 줄은 제외");
}

/// 대문자는 고유명사 자리라 비율에서 빼므로, 남은 본문이 한글 우세면 감지하지 않는다.
#[test]
fn ignores_uppercase_runs() {
    let mut monitor = monitor();
    // 대문자를 빼면 소문자 6자 + 한글 9자(공백 제외)라 한글이 우세하다.
    let text = "The QUICK BROWN FOX with 한글 문장이 이어지고 한글 비중이 더 크다";
    assert_eq!(
        first_hit(&mut monitor, text),
        None,
        "대문자 제외 후 한글 우세라 감지 없음"
    );
}

/// 짧은 줄과 대문자를 빼도 남은 본문이 이탈이면 감지한다.
#[test]
fn detects_after_correction() {
    let mut monitor = monitor();
    let text = "OK\nHI\nthis is a long english sentence without hangul that should be detected";
    let hit = first_hit(&mut monitor, text);
    assert!(hit.is_some(), "보정 뒤에도 이탈 본문은 감지");
}
