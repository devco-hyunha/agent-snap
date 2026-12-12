//! 규범 앞머리에 AGENTS.md 원문을 붙여 시스템 프롬프트를 만듦.
//! AGENTS.md 읽기·계층 규칙은 이 파일 밖.

use crate::locale::agent::SYSTEM_PROJECT_RULES_MARK;

/// 규범 뒤에 AGENTS.md 원문을 붙인 시스템 프롬프트 본문.
pub fn system_text(norms: &str, project_rules: Option<&str>) -> String {
    let Some(rules) = project_rules
        .map(str::trim)
        .filter(|rules| !rules.is_empty())
    else {
        return norms.to_owned();
    };
    format!("{norms}\n\n{SYSTEM_PROJECT_RULES_MARK}\n{rules}")
}
