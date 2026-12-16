//! 언어 혼합 감시 음성 시험. 정상 한국어 문장에서 감지 없음을 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 정상 한국어 문장이면 감지하지 않는다.
#[test]
fn passes_plain_korean_sentence() {
    let mut monitor = monitor();
    assert_eq!(
        first_hit(
            &mut monitor,
            "감시기는 규칙 기반으로 문장을 살피고 결과를 돌려준다"
        ),
        None
    );
}

/// 영어·숫자·기호가 섞인 문장이면 감지하지 않는다.
#[test]
fn passes_latin_digits_and_symbols() {
    let mut monitor = monitor();
    assert_eq!(
        first_hit(
            &mut monitor,
            "cargo test로 검증하고 exit code 0을 확인한다 (2026-12-15)"
        ),
        None
    );
}

/// 한글 자모(패치움)는 감지하지 않는다.
#[test]
fn passes_hangul_jamo() {
    let mut monitor = monitor();
    assert_eq!(first_hit(&mut monitor, "ㅗㅑ ㅎㅏㄴ ㅁㄹ"), None);
}
