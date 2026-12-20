//! `monitor` 값 검증. 키 5종·모드 3종·상한 범위·감시 켜기 4종·전략 이름 4종 확인.

use serde_json::Map;
use serde_json::Value;

use crate::config::validate::error::ValidationError;
use crate::config::validate::values::num::is_integer_between;
use crate::consts::limits::ALLOWED_MONITOR_KEYS;
use crate::consts::limits::ALLOWED_MONITOR_RULE_KEYS;
use crate::consts::limits::ALLOWED_MONITOR_STRATEGY_KEYS;
use crate::consts::limits::ALLOWED_STRATEGY_NAMES;
use crate::consts::monitor::CORRECTION_MAX_ATTEMPTS_MAX;
use crate::consts::monitor::CORRECTION_MAX_ATTEMPTS_MIN;
use crate::locale::validate::MONITOR_BLOCK;
use crate::monitor::is_mode_name;

/// `monitor` 블록 확인. 키 5종과 칸별 형식. 모르는 키는 `monitor.<항목>` 이름으로 거부.
pub(super) fn check_monitor(monitor: Option<&Value>) -> Result<(), ValidationError> {
    let Some(monitor) = monitor.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = monitor.as_object() else {
        return Err(ValidationError::MonitorRejected {
            item: MONITOR_BLOCK.to_owned(),
        });
    };
    check_monitor_items(items)?;
    check_rules(items.get("rules"))?;
    check_strategy(items.get("strategy"))
}

/// `monitor` 키 이름과 값 하나씩 확인. `rules`는 별도 함수가 검증.
fn check_monitor_items(items: &Map<String, Value>) -> Result<(), ValidationError> {
    for (key, value) in items {
        let is_known = ALLOWED_MONITOR_KEYS.contains(&key.as_str());
        if !is_known {
            return Err(ValidationError::MonitorRejected {
                item: format!("monitor.{key}"),
            });
        }
        if !is_valid_monitor_value(key, value) {
            return Err(ValidationError::MonitorRejected {
                item: format!("monitor.{key}"),
            });
        }
    }
    Ok(())
}

/// 키별 값 형식. 켜기는 참/거짓, 모드는 목록 안 문자열, 상한은 정수 범위.
fn is_valid_monitor_value(key: &str, value: &Value) -> bool {
    match key {
        "mode" => is_mode_value(value),
        "correction_max_attempts" => is_integer_between(
            value,
            CORRECTION_MAX_ATTEMPTS_MIN,
            CORRECTION_MAX_ATTEMPTS_MAX,
        ),
        // `rules`·`strategy`는 별도 함수가 검사하므로 여기선 형식을 보지 않음.
        "rules" | "strategy" => value.is_object(),
        _ => value.is_boolean(),
    }
}

/// `mode` 값: 모드 이름 목록(정본 `setting_names`) 안 문자열인지 확인.
fn is_mode_value(value: &Value) -> bool {
    value.as_str().is_some_and(is_mode_name)
}

/// `rules` 확인. 켜기 4종만 인정. 블록 자체가 객체가 아니면 거부.
fn check_rules(rules: Option<&Value>) -> Result<(), ValidationError> {
    let Some(rules) = rules.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = rules.as_object() else {
        return Err(ValidationError::MonitorRejected {
            item: MONITOR_BLOCK.to_owned(),
        });
    };
    for (key, value) in items {
        let is_known = ALLOWED_MONITOR_RULE_KEYS.contains(&key.as_str());
        if !is_known || !value.is_boolean() {
            return Err(ValidationError::MonitorRejected {
                item: format!("monitor.rules.{key}"),
            });
        }
    }
    Ok(())
}

/// `strategy` 확인. 전략 이름 4종만 인정. 블록 자체가 객체가 아니면 거부.
fn check_strategy(strategy: Option<&Value>) -> Result<(), ValidationError> {
    let Some(strategy) = strategy.filter(|value| !value.is_null()) else {
        return Ok(());
    };
    let Some(items) = strategy.as_object() else {
        return Err(ValidationError::MonitorRejected {
            item: MONITOR_BLOCK.to_owned(),
        });
    };
    for (key, value) in items {
        let is_known = ALLOWED_MONITOR_STRATEGY_KEYS.contains(&key.as_str());
        let is_name = value
            .as_str()
            .is_some_and(|name| ALLOWED_STRATEGY_NAMES.contains(&name));
        if !is_known || !is_name {
            return Err(ValidationError::MonitorRejected {
                item: format!("monitor.strategy.{key}"),
            });
        }
    }
    Ok(())
}
