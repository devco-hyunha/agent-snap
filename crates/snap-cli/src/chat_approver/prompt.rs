//! 승인 입력 해석과 터미널 프롬프트 읽기.

use std::io::Write;

use snap_core::locale::chat::CHAT_APPROVAL_INPUT_PROMPT;

use super::choice::ApprovalChoice;

/// 사용자 입력 한 줄을 승인 선택으로 해석함. 빈 입력·알 수 없는 값은 모두 거부.
#[must_use]
pub fn parse_approval_choice(input: &str) -> ApprovalChoice {
    match input.trim().to_ascii_lowercase().as_str() {
        "1" | "y" | "yes" => ApprovalChoice::Once,
        "2" | "s" | "session" | "a" | "always" => ApprovalChoice::Session,
        _ => ApprovalChoice::Reject,
    }
}

/// 프롬프트를 출력하고 한 줄을 읽어 승인 선택으로 바꿈. EOF·오류는 거부.
pub(super) fn ask_stdin(prompt: &str) -> ApprovalChoice {
    println!("\n{prompt}");
    print!("{CHAT_APPROVAL_INPUT_PROMPT}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => ApprovalChoice::Reject,
        Ok(_) => parse_approval_choice(&line),
    }
}
