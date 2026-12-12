//! 규칙 테이블 판정. `deny → ask → allow` 순서로 첫 매칭을 찾고, 어디에도 안 걸리면 확인으로 둠.

use crate::consts::rules::RULE_EVALUATION_ORDER;
use crate::tools::approval::rule_type::RuleRow;
use crate::tools::approval::rule_type::RuleVerdict;

/// 규칙 테이블 판정 결과. 거부·확인·허락과 함께 걸린 행.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleOutcome {
    /// 최종 판정.
    pub verdict: RuleVerdict,

    /// 판정을 정한 행. 첫 매칭이 없으면 없음.
    pub matched: Option<RuleRow>,
}

/// 규칙 테이블 판정 한 번. `deny → ask → allow` 순서로 첫 매칭을 찾음.
/// `matches`가 각 행에 걸리는지 정하는 함수이고, 이 함수는 결과 순서만.
pub fn judge(
    table: &[RuleRow],
    mut matches: impl FnMut(&RuleRow, &str, &str) -> bool,
    action: &str,
    target: &str,
) -> RuleOutcome {
    for effect in [RuleVerdict::Deny, RuleVerdict::Ask, RuleVerdict::Allow] {
        if let Some(row) = table
            .iter()
            .find(|row| row.effect == verdict_name(effect) && matches(row, action, target))
        {
            return RuleOutcome {
                verdict: effect,
                matched: Some(row.clone()),
            };
        }
    }
    RuleOutcome {
        verdict: RuleVerdict::Ask,
        matched: None,
    }
}

/// 판정 결과를 규칙 파일의 효과 문자열로 이름.
fn verdict_name(verdict: RuleVerdict) -> &'static str {
    match verdict {
        RuleVerdict::Deny => RULE_EVALUATION_ORDER[0],
        RuleVerdict::Ask => RULE_EVALUATION_ORDER[1],
        RuleVerdict::Allow => RULE_EVALUATION_ORDER[2],
    }
}
