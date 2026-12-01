//! chunked 프래이밍 모듈 선언과 재수출. 타입 정의와 해체 함수를 파일로 나눔.
mod parse;
mod r#type;

pub(crate) use parse::read_frame;
pub(crate) use r#type::ChunkRead;
