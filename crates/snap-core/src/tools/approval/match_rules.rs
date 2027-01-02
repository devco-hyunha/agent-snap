//! 규칙 행 걸림 판정. 동작 단위가 행의 `action`과 같고, `resource` 패턴이 접두·글롭으로 걸리는지 봄.

use crate::tools::approval::rule_type::RuleRow;

/// 규칙 한 행이 주어진 동작에 걸리는지.
/// `action`은 완전 일치, `resource`는 빈 문자열(전체)·`*` 와일드카드·접두 매칭을 지원.
pub fn matches_rule(rule: &RuleRow, action: &str, target: &str) -> bool {
    let action_matches = rule.action == action;
    let resource_matches = rule.resource.is_empty()
        || if rule.resource.contains('*') {
            wildcard_match(&rule.resource, target)
        } else {
            starts_with(&rule.resource, target)
        };
    action_matches && resource_matches
}

/// `*` 와일드카드 패턴 매칭(명령 문자열·파일 경로 패턴 지원).
fn wildcard_match(pattern: &str, target: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let mut rest = target;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if idx == 0 {
            let Some(after) = rest.strip_prefix(part) else {
                return false;
            };
            rest = after;
        } else if idx == parts.len() - 1 && !pattern.ends_with('*') {
            return rest.ends_with(part);
        } else {
            let Some(pos) = rest.find(part) else {
                return false;
            };
            rest = &rest[pos + part.len()..];
        }
    }
    true
}

/// 문자열 접두. 첫 글자부터 하나씩 비교.
pub(crate) const fn starts_with(pattern: &str, target: &str) -> bool {
    let pattern_bytes = pattern.as_bytes();
    let target_bytes = target.as_bytes();
    if pattern_bytes.len() > target_bytes.len() {
        return false;
    }
    let mut index = 0usize;
    while index < pattern_bytes.len() {
        if pattern_bytes[index] != target_bytes[index] {
            return false;
        }
        index += 1;
    }
    true
}
