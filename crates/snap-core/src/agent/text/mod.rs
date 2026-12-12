//! 글자 형식 텍스트 프로토콜 모듈 선언과 재수출.
//! 왕복 골격은 루프 왕복 조립 파일 `agent/round.rs`가 맡고, 이 폴더는 조립·복원·스키마 대조·결과 타입만 맡음.
mod outcome;
mod request;
mod restore;
mod schema;

pub use outcome::TextRestore;
pub use request::text_messages;
pub use restore::restore_text_call;
