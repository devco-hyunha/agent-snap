//! 시스템 프롬프트 조립 자리. 규범 앞머리와 AGENTS.md 원문 붙이기만 담음.
//!
//! AGENTS.md 읽기·계층 규칙은 03-5가 만든다. 이 파일은 받은 원문만 붙인다.

use crate::locale::agent::SYSTEM_PROJECT_RULES_MARK;

/// 규범을 앞머리에 두고 AGENTS.md 원문을 뒤따라 붙인 시스템 프롬프트 본문.
pub fn system_text(norms: &str, project_rules: Option<&str>) -> String {
    let Some(rules) = project_rules
        .map(str::trim)
        .filter(|rules| !rules.is_empty())
    else {
        return norms.to_owned();
    };
    format!("{norms}\n\n{SYSTEM_PROJECT_RULES_MARK}\n{rules}")
}
