//! 등록 목록을 요청 본문 `tools` 배열로 조립하는 자리. 정의 객체 만들기만 담음.

use serde_json::Map;
use serde_json::Value;
use serde_json::json;

use crate::tools::Tool;
use crate::tools::ToolRegistry;

/// 등록한 도구 정의를 OpenAI `tools` 배열 항목으로 옮김.
///
/// 항목 하나는 `{"type":"function","function":{name,description,parameters}}` 형식.
pub fn tools_spec(registry: &ToolRegistry) -> Vec<Value> {
    registry
        .tools()
        .iter()
        .map(|tool| json!({"type": "function", "function": function_of(tool.as_ref())}))
        .collect()
}

/// 도구 하나를 `function` 객체로 옮김.
fn function_of(tool: &dyn Tool) -> Value {
    let mut function = Map::new();
    function.insert("name".to_owned(), Value::String(tool.name().to_owned()));
    function.insert(
        "description".to_owned(),
        Value::String(tool.description().to_owned()),
    );
    function.insert("parameters".to_owned(), tool.schema());
    Value::Object(function)
}
