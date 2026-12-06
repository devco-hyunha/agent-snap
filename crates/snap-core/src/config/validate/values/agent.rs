//! `agent` 값 검증. 키 3종과 1 이상 정수 확인.

use serde_json::Map;
use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::values::num::is_integer_at_least;
use crate::consts::limits::AGENT_SECONDS_MIN;
use crate::consts::limits::ALLOWED_AGENT_KEYS;
use crate::locale::validate::AGENT_BLOCK;

/// `agent` 키 3종과 값. 모르는 키는 `agent.<항목>` 이름으로 거부.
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
        if !is_integer_at_least(value, AGENT_SECONDS_MIN) {
            return Err(ValidationError::AgentRejected {
                item: format!("agent.{key}"),
            });
        }
    }
    Ok(())
}
