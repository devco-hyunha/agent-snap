//! 규칙 테이블 판정 순서 시험. `deny → ask → allow` 첫 매칭과 동작 단위 판별을 확인한다.

use snap_core::tools::RuleRow;
use snap_core::tools::RuleVerdict;
use snap_core::tools::judge;
use snap_core::tools::matches_rule;

/// 규칙 한 행 묶음.
fn row(action: &str, resource: &str, effect: &str) -> RuleRow {
    RuleRow {
        action: action.to_owned(),
        resource: resource.to_owned(),
        effect: effect.to_owned(),
    }
}

/// `deny` 규칙이 `allow`보다 먼저 이긴다(행 순서가 반대여도 결과 순서가 우선).
#[test]
fn deny_wins_over_allow_regardless_of_row_order() {
    let table = vec![row("실행", "git", "allow"), row("실행", "git", "deny")];

    let outcome = judge(&table, matches_rule, "실행", "git");

    assert_eq!(outcome.verdict, RuleVerdict::Deny, "deny rule wins first");
}

/// `ask` 규칙이 `allow`보다 먼저 이긴다.
#[test]
fn ask_wins_over_allow() {
    let table = vec![row("실행", "docker", "allow"), row("실행", "docker", "ask")];

    let outcome = judge(&table, matches_rule, "실행", "docker");

    assert_eq!(
        outcome.verdict,
        RuleVerdict::Ask,
        "ask rule wins before allow"
    );
}

/// `deny` 규칙이 `ask` 규칙보다 먼저 이긴다.
#[test]
fn deny_wins_over_ask() {
    let table = vec![row("실행", "rm", "ask"), row("실행", "rm", "deny")];

    let outcome = judge(&table, matches_rule, "실행", "rm");

    assert_eq!(outcome.verdict, RuleVerdict::Deny, "deny wins before ask");
}

/// 어디에도 안 걸리면 확인(`ask`)으로 둔다.
#[test]
fn no_match_falls_back_to_ask() {
    let table = vec![row("읽기", "", "allow")];

    let outcome = judge(&table, matches_rule, "실행", "git");

    assert_eq!(
        outcome.verdict,
        RuleVerdict::Ask,
        "unmatched action defaults to ask"
    );
    assert!(outcome.matched.is_none(), "no matched row is reported");
}

/// 판정을 정한 행이 결과에 함께 실린다.
#[test]
fn matched_row_is_reported() {
    let table = vec![row("쓰기", "src", "deny")];

    let outcome = judge(&table, matches_rule, "쓰기", "src");

    assert_eq!(outcome.verdict, RuleVerdict::Deny, "deny rule matches");
    assert_eq!(
        outcome.matched,
        Some(row("쓰기", "src", "deny")),
        "matched row is reported"
    );
}

/// 규칙이 도구 이름이 아니라 동작 단위로 걸린다(같은 도구라도 동작이 다르면 다른 결과).
#[test]
fn rules_match_action_not_tool_name() {
    let table = vec![row("실행", "git", "deny"), row("읽기", "git", "allow")];

    let run = judge(&table, matches_rule, "실행", "git");
    let read = judge(&table, matches_rule, "읽기", "git");

    assert_eq!(run.verdict, RuleVerdict::Deny, "실행 동작은 거부된다");
    assert_eq!(read.verdict, RuleVerdict::Allow, "읽기 동작은 허락된다");
}

/// 빈 `resource`는 모든 대상에 걸린다.
#[test]
fn empty_resource_matches_everything() {
    let table = vec![row("실행", "", "deny")];

    let outcome = judge(&table, matches_rule, "실행", "아무 대상");

    assert_eq!(
        outcome.verdict,
        RuleVerdict::Deny,
        "empty resource matches all"
    );
}

/// `resource`는 접두 매칭이다. 접두가 같으면 걸리고 다르면 안 걸린다.
#[test]
fn resource_matches_by_prefix() {
    let table = [row("실행", "git ", "deny")];

    let hit = matches_rule(&table[0], "실행", "git push");
    let miss = matches_rule(&table[0], "실행", "docker push");

    assert!(hit, "prefix match hits");
    assert!(!miss, "different prefix misses");
}
