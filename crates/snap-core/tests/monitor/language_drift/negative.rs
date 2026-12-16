//! 언어 이탈 감시 음성 시험. 정상 한국어 문장에서 감지 없음을 확인한다.

use super::materials::first_hit;
use super::materials::monitor;

/// 정상 한국어 문장이면 감지하지 않는다.
#[test]
fn passes_plain_korean_paragraph() {
    let mut monitor = monitor();
    let text = "감시기는 규칙 기반으로 문장을 살피고 결과를 돌려준다.\
                스트림 표시 경로를 막지 않게 별도 태스크로 돈다.";
    assert_eq!(
        first_hit(&mut monitor, text),
        None,
        "정상 한국어는 감지 없음"
    );
}

/// 한글과 영어 용어가 섞인 문장도 이탈이 절반을 넘지 않으면 감지하지 않는다.
#[test]
fn passes_korean_with_latin_terms() {
    let mut monitor = monitor();
    let text = "cargo test로 검증하고 clippy 경고를 모두 지운 뒤 커밋 허락을 받고,\
                다음 단계에서 브랜치를 정리한다. 검증 명령은 세 가지이고 종료 코드를 본다.";
    assert_eq!(first_hit(&mut monitor, text), None, "용어 섞림은 감지 없음");
}

/// 숫자만 있는 문장은 감지하지 않는다.
#[test]
fn passes_digit_only_line() {
    let mut monitor = monitor();
    let text = "100 200 300 400 500 600 700 800 900 1000";
    assert_eq!(first_hit(&mut monitor, text), None, "숫자는 감지하지 않음");
}
