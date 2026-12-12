//! 설정 기본값 도구 호출 형식 시험. `tool_call_form` 생략 시 기본값.
use std::path::Path;

use snap_core::agent::ToolCallFormat;
use snap_core::config::config_from_str;
use snap_core::consts::defaults::DEFAULT_TOOL_CALL_FORM;

const PATH: &str = "dir/snap.jsonc";

#[test]
fn omitted_tool_call_form_defaults_to_openai() {
    let text = r#"{ "endpoints": [{ "name": "primary", "base_url": "https://example.invalid", "kind": "ollama",
      "models": [{ "name": "small", "id": "small-id" }] }] }"#;

    let config = config_from_str(text, Path::new(PATH)).expect("test reads model without form");

    assert_eq!(
        config.endpoints[0].models[0].tool_call_form,
        ToolCallFormat::Openai
    );
    assert_eq!(
        DEFAULT_TOOL_CALL_FORM,
        ToolCallFormat::Openai,
        "default constant names the openai form"
    );
}
