//! `ask_user` 도구 모듈 선언과 재수출. 트레이트 구현은 `tool`, 질문 문구 조립은 `question`,
//! 배치 기록 대기 목록은 `list`가 각각 맡음.

mod list;
mod question;
mod record;
mod tool;

pub use list::QuestionList;
pub use question::ask_question_text;
pub use record::QuestionRecord;
pub use record::QuestionState;
pub use tool::AskUser;
