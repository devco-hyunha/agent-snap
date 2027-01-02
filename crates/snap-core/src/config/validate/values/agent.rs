//! `agent` 값 검증. 정수 키 5종(1 이상)과 불리언 도구 그룹 키 3종 확인.

use serde_json::Map;
use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::values::num::is_integer_at_least;
use crate::consts::limits::AGENT_SECONDS_MIN;
use crate::consts::limits::ALLOWED_AGENT_BOOL_KEYS;
use crate::consts::limits::ALLOWED_AGENT_KEYS;
use crate::locale::validate::AGENT_BLOCK;

/// `agent` 키와 값 확인. 모르는 키나 타입 불일치는 `agent.<항목>` 이름으로 거부.
pub(super) fn check_agent(agent: Option<&Value>) -> Result<(), ValidationError> {
    let Some(agent) = agent.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = agent.as_object() else {
        return Err(ValidationError::AgentRejected {
            item: AGENT_BLOCK.to_owned(),
        });
    };
    check_agent_items(items)
}

/// `agent` 키 이름과 값 하나씩 확인.
fn check_agent_items(items: &Map<String, Value>) -> Result<(), ValidationError> {
    for (key, value) in items {
        let is_known = ALLOWED_AGENT_KEYS.contains(&key.as_str());
        if !is_known {
            return Err(ValidationError::AgentRejected {
                item: format!("agent.{key}"),
            });
        }
        let valid = if ALLOWED_AGENT_BOOL_KEYS.contains(&key.as_str()) {
            value.is_boolean()
        } else if key == "max_cost" {
            value.as_f64().is_some_and(|v| v.is_finite() && v > 0.0)
        } else {
            is_integer_at_least(value, AGENT_SECONDS_MIN)
        };
        if !valid {
            return Err(ValidationError::AgentRejected {
                item: format!("agent.{key}"),
            });
        }
    }
    Ok(())
}
