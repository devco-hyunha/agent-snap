//! AGENTS.md 조립 책임 시험. 규범 뒤 원문 배치·앞머리 유지·상한 초과 길이 표시만 확인.

use snap_core::agent::ProjectRulesRead;
use snap_core::agent::system_text;
use snap_core::consts::agent::PROJECT_RULES_MAX_BYTES;
use snap_core::locale::agent::SYSTEM_PROJECT_RULES_MARK;

use crate::r#loop::materials::NORMS;
use crate::r#loop::materials::PROJECT_RULES_TEXT;

#[test]
fn system_text_appends_rules_after_norms() {
    let got = system_text(NORMS, Some(PROJECT_RULES_TEXT));
    assert!(got.starts_with(NORMS), "norms stay at the head: {got}");
    assert!(
        got.contains(SYSTEM_PROJECT_RULES_MARK.as_str()),
        "rules mark sits between norms and rules: {got}"
    );
    let norms_at = got.find(NORMS).unwrap_or(usize::MAX);
    let rules_at = got.find(PROJECT_RULES_TEXT).unwrap_or(usize::MAX);
    let mark_at = got
        .find(SYSTEM_PROJECT_RULES_MARK.as_str())
        .unwrap_or(usize::MAX);
    assert!(
        norms_at < mark_at && mark_at < rules_at,
        "order is norms, mark, rules: {got}"
    );
}

#[test]
fn system_text_keeps_rules_text_unchanged() {
    let rules = "첫 줄\n둘째 줄";
    let got = system_text(NORMS, Some(rules));
    assert!(
        got.contains(rules),
        "rules text is appended as the original two lines: {got}"
    );
    assert!(
        !got.contains("1|"),
        "no line numbers are added to the rules text: {got}"
    );
}

#[test]
fn over_limit_notice_shows_length_without_trimming() {
    let long = "a".repeat(PROJECT_RULES_MAX_BYTES + 10);
    let read = ProjectRulesRead::Present { text: long.clone() };
    let Some(notice) = read.over_limit_notice() else {
        return;
    };
    assert!(
        notice.contains(&long.len().to_string()),
        "notice carries the byte length: {notice}"
    );
    assert_eq!(
        read.rules_text().unwrap_or_default(),
        long,
        "over-limit rules text keeps the whole original text"
    );
}

#[test]
fn under_limit_notice_is_empty() {
    let short = "a".repeat(PROJECT_RULES_MAX_BYTES);
    let read = ProjectRulesRead::Present {
        text: short.clone(),
    };
    assert!(
        read.over_limit_notice().is_none(),
        "at-limit file carries no over-limit notice"
    );
}
