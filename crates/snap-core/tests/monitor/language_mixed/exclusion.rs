//! 언어 혼합 감시 제외 시험. 코드 블록·인라인 코드·경로의 한자·영어는 감지하지 않는다.

use super::materials::first_hit;
use super::materials::monitor;

/// 코드 블록 안의 한자·영어는 감지하지 않는다(AC 1).
#[test]
fn ignores_code_block() {
    let mut monitor = monitor();
    let text = "설명이다\n```rust\nlet 変数 = \"kana ひらがな\";\n```\n끝이다";
    assert_eq!(first_hit(&mut monitor, text), None, "코드 블록은 제외");
}

/// 인라인 코드 안의 한자·영어는 감지하지 않는다.
#[test]
fn ignores_inline_code() {
    let mut monitor = monitor();
    let text = "`漢字` 표기와 `日本語`를 코드에 넣지 않는다";
    assert_eq!(first_hit(&mut monitor, text), None, "인라인 코드는 제외");
}

/// 코드 블록 밖 본문에 한자가 있으면 코드 블록은 제외하고 본문을 감지한다.
#[test]
fn detects_outside_code_block() {
    let mut monitor = monitor();
    let text = "표제어 漢字를 본다\n```rust\nlet x = 1;\n```";
    assert_eq!(
        first_hit(&mut monitor, text).map(|span| span.2),
        Some("漢字".to_owned()),
        "본문 감지는 유지"
    );
}

/// 문장 중간의 슬래시 뒤 한자도 감지를 유지한다. 경로 자리가 아니면 제외되지 않는다.
#[test]
fn keeps_detection_after_mid_sentence_slash() {
    let mut monitor = monitor();
    let hit = first_hit(&mut monitor, "가나다/日本語 마다");
    assert_eq!(
        hit.map(|span| span.2),
        Some("日本語".to_owned()),
        "문장 중간의 슬래시는 경로가 아니므로 감지 유지"
    );
}

/// 경로 안의 한자·영어는 감지하지 않는다.
#[test]
fn ignores_paths() {
    let mut monitor = monitor();
    assert_eq!(
        first_hit(&mut monitor, "문서는 docs/日本語/경로에 두고 읽는다"),
        None,
        "경로는 제외"
    );
}
