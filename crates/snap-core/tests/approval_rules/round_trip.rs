//! 규칙 저장 기본 시험. 패턴 단위 저장과 왕복을 확인한다.

use super::materials::Store;
use super::materials::row;
use snap_core::tools::RuleStoreError;
use snap_core::tools::load_rules;
use snap_core::tools::save_rules;

/// 패턴 단위 규칙은 저장된다.
#[test]
fn pattern_rules_are_saved() {
    let store = Store::new();

    let result = save_rules(&store.dir, &[row("실행", "git", "deny")]);

    assert!(result.is_ok(), "pattern rule is saved: {result:?}");
    let text = store.read();
    assert!(text.contains("실행|git|deny"), "rule text is written");
}

/// 빈 폴더에서 읽으면 규칙이 없는 것으로 본다.
#[test]
fn missing_file_loads_empty() {
    let store = Store::new();
    let rules = load_rules(&store.dir);
    assert_eq!(rules, Ok(Vec::new()), "missing file is empty rules");
}

/// 저장한 규칙을 다시 읽어 같은 행 목록으로 되돌린다.
#[test]
fn saved_rules_round_trip() {
    let store = Store::new();
    let rules = vec![
        row("실행", "git push", "deny"),
        row("읽기", "src", "allow"),
        row("쓰기", "", "ask"),
    ];

    let saved = save_rules(&store.dir, &rules);
    assert!(saved.is_ok(), "rules are saved: {saved:?}");
    assert_eq!(load_rules(&store.dir), Ok(rules), "round trip returns rows");
}

/// `#` 주석 줄과 빈 줄은 건너뛰고 규칙 행만 읽는다.
#[test]
fn comment_and_blank_lines_are_skipped() {
    let store = Store::new();
    store.write_file("# 주석 줄\n\n실행|git|deny\n   \n# 또 다른 주석\n읽기|src|allow\n");

    let rules = load_rules(&store.dir);
    assert_eq!(
        rules,
        Ok(vec![
            row("실행", "git", "deny"),
            row("읽기", "src", "allow")
        ]),
        "comments and blank lines are skipped"
    );
}

/// 열이 세 개가 아니면 형식 오류로 거부한다.
#[test]
fn bad_column_count_is_rejected() {
    let store = Store::new();
    store.write_file("실행|git\n읽기|src|allow\n");

    assert_eq!(
        load_rules(&store.dir),
        Err(RuleStoreError::ShapeRejected),
        "two columns are rejected"
    );
}

/// 필수 값이 비면 형식 오류로 거부한다.
#[test]
fn empty_required_value_is_rejected() {
    let store = Store::new();
    store.write_file("|git|deny\n");

    assert_eq!(
        load_rules(&store.dir),
        Err(RuleStoreError::ShapeRejected),
        "empty action is rejected"
    );
}
