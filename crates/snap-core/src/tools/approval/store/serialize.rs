//! 규칙 파일 형식 변환. 행 목록과 텍스트를 서로 옮기는 창구만 둠.

use crate::consts::mcp::MCP_TOOL_ACTION;
use crate::consts::rules::RULE_ACTION_COMMAND;
use crate::consts::rules::RULE_ACTION_EDIT;
use crate::consts::rules::RULE_ACTION_KEY;
use crate::consts::rules::RULE_ACTION_WRITE;
use crate::consts::rules::RULE_EFFECT_KEY;
use crate::consts::rules::RULE_RESOURCE_KEY;
use crate::tools::approval::rule_type::RuleRow;
use crate::tools::approval::store::error::RuleStoreError;

/// 규칙 행 목록을 파일 텍스트로 만듦. 행 하나에 열 세 개를 한 줄로 담음.
pub fn rules_to_text(rules: &[RuleRow]) -> String {
    let mut lines = format!(
        "# snap 승인 규칙. 한 줄에 하나: {action}|{resource}|{effect}\n\
         # {action} 열은 도구별 영문 고정 키({command}·{write}·{edit}·{mcp}). {resource} 열은 도구 이름·명령 접두.\n",
        action = RULE_ACTION_KEY,
        resource = RULE_RESOURCE_KEY,
        effect = RULE_EFFECT_KEY,
        command = RULE_ACTION_COMMAND,
        write = RULE_ACTION_WRITE,
        edit = RULE_ACTION_EDIT,
        mcp = MCP_TOOL_ACTION,
    );
    for rule in rules {
        lines.push_str(&format!(
            "{action}|{resource}|{effect}\n",
            action = rule.action,
            resource = rule.resource,
            effect = rule.effect,
        ));
    }
    lines
}

/// 파일 텍스트를 규칙 행 목록으로 옮김. `#` 주석 줄과 빈 줄은 건너뜀.
/// 열이 세 개가 아니거나 필수 값이 비면 형식 오류로 거부.
pub fn rules_from_text(text: &str) -> Result<Vec<RuleRow>, RuleStoreError> {
    let mut rules = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let columns: Vec<&str> = line.split('|').collect();
        if columns.len() != 3 {
            return Err(RuleStoreError::ShapeRejected);
        }
        let rule = RuleRow {
            action: columns[0].trim().to_owned(),
            resource: columns[1].trim().to_owned(),
            effect: columns[2].trim().to_owned(),
        };
        if rule.action.is_empty() || rule.effect.is_empty() {
            return Err(RuleStoreError::ShapeRejected);
        }
        rules.push(rule);
    }
    Ok(rules)
}
