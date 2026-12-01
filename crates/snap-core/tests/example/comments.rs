//! 예시 파일 시험. `context_window` 안내 주석 내용과 값 미포함.
use snap_core::config::config_from_str;
use snap_core::consts::defaults::DEFAULT_CONTEXT_WINDOW;

use crate::example_file;

#[test]
fn example_file_documents_context_window() {
    let text = std::fs::read_to_string(example_file()).expect("test reads example file");

    // 안내 주석이 값 규칙과 기본값 숫자를 함께 밝힘.
    assert!(
        text.contains("context_window") && text.contains("1 이상 정수") && text.contains("65536"),
        "example file has context_window guide comment"
    );
}

#[test]
fn example_file_documents_tool_call_form() {
    let text = std::fs::read_to_string(example_file()).expect("test reads example file");

    // 안내 주석이 허용값 세 종과 기본값을 함께 밝힘.
    assert!(
        text.contains("tool_call_form")
            && text.contains("openai, text, auto")
            && text.contains("기본은 openai"),
        "example file has tool_call_form guide comment"
    );
}

#[test]
fn example_file_keeps_tool_call_form_unset() {
    let path = example_file();
    let text = std::fs::read_to_string(&path).expect("test reads example file");

    // 주석만 두고 실제 키 칸은 두지 않음. 값은 기본값으로 정규화됨.
    assert!(
        !text.contains("\"tool_call_form\":"),
        "example file has no tool_call_form value"
    );
    let config = config_from_str(&text, &path).expect("test expects example file to pass");
    assert_eq!(
        config.endpoints[0].models[0].tool_call_form,
        snap_core::agent::ToolCallFormat::Openai,
        "unset tool_call_form normalizes to default"
    );
}

#[test]
fn example_file_keeps_context_window_unset() {
    let path = example_file();
    let text = std::fs::read_to_string(&path).expect("test reads example file");

    // 주석만 두고 실제 키 칸은 두지 않음. 값은 기본값으로 정규화됨.
    assert!(
        !text.contains("\"context_window\":"),
        "example file has no context_window value"
    );
    let config = config_from_str(&text, &path).expect("test expects example file to pass");
    assert_eq!(
        config.endpoints[0].models[0].context_window, DEFAULT_CONTEXT_WINDOW,
        "unset context_window normalizes to default"
    );
}
