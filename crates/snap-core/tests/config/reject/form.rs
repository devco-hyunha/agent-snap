//! 설정 거부 도구 호출 형식 시험. `tool_call_form`이 허용값 밖.
use std::path::Path;

use snap_core::config::config_from_str;

const PATH: &str = "dir/snap.jsonc";

/// 허용값 밖 값 목록. 거부 후 입력 값이 오류에 안 나오는지 보는 재료.
const BAD_VALUES: [&str; 4] = ["bogus", "OPENAI", "open ai", "Text"];

#[test]
fn rejects_bad_tool_call_form_values() {
    for value in BAD_VALUES {
        let text = format!(
            r#"{{ "endpoints": [{{ "name": "primary", "base_url": "https://example.invalid", "kind": "ollama",
              "models": [{{ "name": "small", "id": "small-id", "tool_call_form": "{value}" }}] }}] }}"#
        );

        let err =
            config_from_str(&text, Path::new(PATH)).expect_err("test expects bad tool call form");
        let message = err.to_string();

        assert!(
            message.contains("small") && message.contains("tool_call_form"),
            "message names model and option in {text}: {message}"
        );
        assert!(
            !message.contains(value.trim_matches('"')),
            "message hides the input value {value}: {message}"
        );
    }
}

#[test]
fn locale_texts_share_the_option_name() {
    let ko = snap_core::locale::ko::validate::CONFIG_TOOL_CALL_FORM_REJECTED;
    let en = snap_core::locale::en::validate::CONFIG_TOOL_CALL_FORM_REJECTED;

    assert!(
        ko.contains("tool_call_form") && en.contains("tool_call_form"),
        "both locales name the option: ko={ko}, en={en}"
    );
    assert!(
        !ko.is_empty() && !en.is_empty() && ko != en,
        "ko and en are distinct non-empty texts for the same option: ko={ko}, en={en}"
    );
}
