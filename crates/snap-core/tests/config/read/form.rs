//! 설정 읽기 도구 호출 형식 시험. 모델 `tool_call_form` 값 읽기.
use std::path::Path;

use snap_core::agent::ToolCallFormat;
use snap_core::config::config_from_str;

const PATH: &str = "dir/snap.jsonc";

#[test]
fn reads_model_tool_call_form_values() {
    let text = r#"{ "endpoints": [{ "name": "primary", "base_url": "https://example.invalid", "kind": "ollama",
      "models": [{ "name": "small", "id": "small-id", "tool_call_form": "text" },
                 { "name": "large", "id": "large-id", "tool_call_form": "auto" }] }] }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads tool call form");

    assert_eq!(
        config.endpoints[0].models[0].tool_call_form,
        ToolCallFormat::Text
    );
    assert_eq!(
        config.endpoints[0].models[1].tool_call_form,
        ToolCallFormat::Auto
    );
}

#[test]
fn reads_openai_tool_call_form_value() {
    let text = r#"{ "endpoints": [{ "name": "primary", "base_url": "https://example.invalid", "kind": "ollama",
      "models": [{ "name": "small", "id": "small-id", "tool_call_form": "openai" }] }] }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads openai form");

    assert_eq!(
        config.endpoints[0].models[0].tool_call_form,
        ToolCallFormat::Openai
    );
}
