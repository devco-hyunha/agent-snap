//! 확인이 필요한 동작을 `ask_user` 도구 호출로 이어 주는 조립. 문구 조립은 `question`이 맡음.
//! 승인 판정(03-6 계약)은 건드리지 않고, 확인이 필요한 동작만 질문으로 바꿔 호출에 넘김.

use serde_json::Map;
use serde_json::Value;

use crate::consts::ask_user::QUESTION_KEY;
use crate::tools::approval::ApprovalAction;
use crate::tools::ask_user::ask_question_text;

/// 확인이 필요한 동작 하나를 `ask_user` 호출 인자 JSON으로 조립함.
/// 도구 이름·동작 설명은 `ask_question_text`가 질문 문구로 담아 넘김.
pub fn ask_user_call_arguments(action: &ApprovalAction) -> Value {
    let question = ask_question_text(action.description.as_str(), action.command.as_str());
    let mut object = Map::new();
    object.insert(QUESTION_KEY.to_owned(), Value::String(question));
    Value::Object(object)
}
