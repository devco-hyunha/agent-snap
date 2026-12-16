//! 글자 반복 감시 음성 시험. 정상 문장에서 감지 없음을 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 정상 한국어 문장이면 감지하지 않는다.
#[test]
fn passes_plain_korean_sentence() {
    let mut monitor = monitor();
    let text =
        "감시기는 규칙 기반으로 문장을 살피고 결과를 돌려준다. 스트림 표시 경로를 막지 않는다.";
    assert_eq!(
        first_hit(&mut monitor, text),
        None,
        "정상 한국어는 감지 없음"
    );
}

/// 반복하지 않는 영어 문장이면 감지하지 않는다.
#[test]
fn passes_plain_english_sentence() {
    let mut monitor = monitor();
    let text = "the monitor scans each chunk and reports one detection at a time";
    assert_eq!(
        first_hit(&mut monitor, text),
        None,
        "반복 없는 영어는 감지 없음"
    );
}

/// 구분자가 한 번씩만 들어 있어도 감지하지 않는다.
#[test]
fn passes_single_punctuation() {
    let mut monitor = monitor();
    let text = "감시 결과: 없음, 다음 단계: 커밋 허락.";
    assert_eq!(
        first_hit(&mut monitor, text),
        None,
        "구분자 개별 출현은 감지 없음"
    );
}
