//! 모델 값 검증. `reasoning`·`extra`·`context_window`·`tool_call_form`·`sampling` 확인.
//! 엔드포인트 값 검증(`endpoint`)은 `kind`·`base_url`만 맡고, 이 파일은 모델 칸만 맡음.

use serde_json::Value;

use crate::agent::format::ToolCallFormat;
use crate::config::validate::error::ValidationError;
use crate::config::validate::values::num::is_integer_at_least;
use crate::config::validate::values::sampling::check_sampling;
use crate::consts::limits::CONTEXT_WINDOW_MIN;
use crate::consts::limits::RESERVED_EXTRA_KEYS;
use crate::llm::ReasoningEffort;

/// 엔드포인트 하나의 `models` 목록을 도는 모델 값 확인.
pub(super) fn check_models(endpoint: &Value) -> Result<(), ValidationError> {
    let Some(models) = endpoint.get("models").and_then(Value::as_array) else {
        return Ok(());
    };
    for model in models {
        check_model(model)?;
    }
    Ok(())
}

/// 모델 하나의 `reasoning`·`extra`·`context_window`·`tool_call_form`·`sampling` 확인.
fn check_model(model: &Value) -> Result<(), ValidationError> {
    let model_name = model
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned();
    check_reasoning(model, &model_name)?;
    check_extra(model, &model_name)?;
    check_context_window(model, &model_name)?;
    check_tool_call_form(model, &model_name)?;
    check_pricing_and_caching(model, &model_name)?;
    check_sampling(model.get("sampling"), Some(&model_name))?;
    Ok(())
}

/// `reasoning`이 허용값인지 확인. 허용 강도의 한 정의는 `ReasoningEffort`.
fn check_reasoning(model: &Value, model_name: &str) -> Result<(), ValidationError> {
    let Some(reasoning) = model.get("reasoning").and_then(Value::as_str) else {
        return Ok(());
    };
    let is_allowed = ReasoningEffort::from_setting(reasoning).is_some();
    if is_allowed {
        return Ok(());
    }
    Err(ValidationError::ReasoningRejected {
        model: model_name.to_owned(),
    })
}

/// `extra`에 예약 키가 있으면 거부. `extra` 값은 빼 둠.
fn check_extra(model: &Value, model_name: &str) -> Result<(), ValidationError> {
    let Some(extra) = model.get("extra").and_then(Value::as_object) else {
        return Ok(());
    };
    let Some(key) = RESERVED_EXTRA_KEYS
        .iter()
        .find(|key| extra.keys().any(|name| name.as_str() == **key))
    else {
        return Ok(());
    };
    Err(ValidationError::ExtraReservedKey {
        model: model_name.to_owned(),
        key: (*key).to_owned(),
    })
}

/// `context_window`가 1 이상 정수인지 확인. 칸이 없으면 기본값 정규화가 채움.
fn check_context_window(model: &Value, model_name: &str) -> Result<(), ValidationError> {
    let Some(value) = model.get("context_window") else {
        return Ok(());
    };
    if is_integer_at_least(value, CONTEXT_WINDOW_MIN) {
        return Ok(());
    }
    Err(ValidationError::ContextWindowRejected {
        model: model_name.to_owned(),
    })
}

/// `tool_call_form`이 허용값인지 확인. 허용 형식의 한 정의는 `ToolCallFormat`.
fn check_tool_call_form(model: &Value, model_name: &str) -> Result<(), ValidationError> {
    let Some(raw) = model.get("tool_call_form").and_then(Value::as_str) else {
        return Ok(());
    };
    let is_allowed = ToolCallFormat::from_setting(raw).is_some();
    if is_allowed {
        return Ok(());
    }
    Err(ValidationError::ToolCallFormRejected {
        model: model_name.to_owned(),
    })
}

/// 모델 선택 단가(유한 비음수) 및 `prompt_caching`(불리언) 확인.
fn check_pricing_and_caching(model: &Value, model_name: &str) -> Result<(), ValidationError> {
    if let Some(caching) = model.get("prompt_caching")
        && !caching.is_boolean()
    {
        return Err(ValidationError::AgentRejected {
            item: format!("{model_name}.prompt_caching"),
        });
    }
    for key in [
        "input_cost_per_1m",
        "output_cost_per_1m",
        "cached_input_cost_per_1m",
    ] {
        if let Some(val) = model.get(key)
            && !val.as_f64().is_some_and(|n| n.is_finite() && n >= 0.0)
        {
            return Err(ValidationError::AgentRejected {
                item: format!("{model_name}.{key}"),
            });
        }
    }
    Ok(())
}
