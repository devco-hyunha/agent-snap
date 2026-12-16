//! 언어 이탈 감시 오탐 사례 시험. 사용자가 요청한 다른 언어 문장·용어가 있어도 감지하지 않는다(AC 7).

use super::materials::first_hit;
use super::materials::monitor;

/// 다른 언어 인용 문장이 섞여 있어도 한글 본문이 우세하면 감지하지 않는다.
#[test]
fn passes_mixed_quote_session() {
    let mut monitor = monitor();
    let text = "사용자가 \"Bonjour le monde, comment ça va?\" 라고 프랑스어 인용을 요청했다.\
                답변은 한국어로 쓰고, 인용 원문은 그대로 둔다. 이렇게 하면 요청 의도를 지킬 수 있다.";
    assert_eq!(first_hit(&mut monitor, text), None, "인용 섞림은 감지 없음");
}

/// 영어 용어가 긴 문장에 섞여 있어도 감지하지 않는다.
#[test]
fn passes_latin_term_heavy_session() {
    let mut monitor = monitor();
    let text = "이 세션에서는 refactoring과 naming, 그리고 error handling에 대한 논의를 이어간다.\
                다음 단계에서는 testing 계획을 세우고 workflow를 정리한 뒤 커밋 절차를 확인한다.";
    assert_eq!(first_hit(&mut monitor, text), None, "용어 밀집은 감지 없음");
}

/// 짧은 다른 언어 요청 문장만으로 감지하지 않는다.
#[test]
fn passes_short_foreign_request() {
    let mut monitor = monitor();
    let text = "summarize this please";
    assert_eq!(first_hit(&mut monitor, text), None, "짧은 요청은 감지 없음");
}
