//! `Tool::schema()` 기반 도구 인자 JSON 스키마 일괄 검증.

use serde_json::Value;

use crate::tools::Tool;

/// 도구 스키마와 인자 JSON을 검증하고 위반 시 짧은 한 줄 오류 반환.
pub fn validate_tool_arguments(tool: &dyn Tool, arguments: &Value) -> Result<(), String> {
    let schema = tool.schema();
    let Ok(validator) = jsonschema::validator_for(&schema) else {
        return Ok(());
    };
    if let Err(err) = validator.validate(arguments) {
        return Err(err.to_string());
    }
    Ok(())
}
