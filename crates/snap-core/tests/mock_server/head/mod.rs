//! 응답 머리 모듈 선언과 재수출. 타입 정의와 읽기 함수를 파일로 나눔.
mod parse;
mod r#type;

pub(crate) use parse::read_headers;
pub(crate) use parse::read_line;
pub(crate) use parse::read_status_line;
pub(crate) use r#type::Head;
