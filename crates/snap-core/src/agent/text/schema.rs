//! 글자 형식 복원의 스키마 대조. 공용 `jsonschema` 검증기 정본을 재사용.

use serde_json::Value;

use crate::tools::Tool;
use crate::tools::validate_tool_arguments;

/// 스키마와 인자 JSON의 일치 여부 검증.
pub(super) fn is_valid_arguments(tool: &dyn Tool, arguments: &Value) -> bool {
    validate_tool_arguments(tool, arguments).is_ok()
}
