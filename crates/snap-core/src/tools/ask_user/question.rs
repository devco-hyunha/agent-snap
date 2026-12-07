//! 확인 규칙이 걸린 동작을 사용자 질문 문구로 바꿈. 문구 조립만 맡음.
//! 확인 규칙 판정 자체는 승인 규칙(T2 범위)이 맡고, 이 파일은 걸린 뒤의 질문 만들기만 맡음.

use crate::locale::ask_user::ASK_USER_QUESTION_ACTION;

/// 확인이 필요한 동작 하나를 사용자에게 물을 질문 문구로 만듦.
/// 도구 이름과 동작 설명을 함께 밝힘.
pub fn ask_question_text(tool_name: &str, action: &str) -> String {
    format!("{ASK_USER_QUESTION_ACTION}: {tool_name} ({action})")
}
