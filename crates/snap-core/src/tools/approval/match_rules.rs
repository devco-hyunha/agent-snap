//! 규칙 행 걸림 판정. 동작 단위가 행의 `action`과 같고, `resource` 패턴이 접두로 걸리는지 봄.

use crate::tools::approval::rule_type::RuleRow;

/// 규칙 한 행이 주어진 동작에 걸리는지.
/// `action`은 완전 일치, `resource`는 접두 매칭(빈 문자열이면 모두 걸림).
pub fn matches_rule(rule: &RuleRow, action: &str, target: &str) -> bool {
    let action_matches = rule.action == action;
    let resource_matches = rule.resource.is_empty() || starts_with(&rule.resource, target);
    action_matches && resource_matches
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
