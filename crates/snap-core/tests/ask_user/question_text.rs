//! 질문 문구 조립 시험. 확인 규칙이 걸린 동작의 질문 문구 변화 확인.

use snap_core::tools::ask_question_text;

/// 확인이 걸린 동작은 도구 이름과 동작 설명이 든 질문 문구임.
#[test]
fn action_becomes_question_text() {
    let text = ask_question_text("run_command", "명령 실행 (git push)");
    assert!(
        text.contains("run_command"),
        "question names the tool: {text}"
    );
    assert!(
        text.contains("git push"),
        "question names the action: {text}"
    );
}
