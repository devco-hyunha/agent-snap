//! 인코딩 감지·변환 창구. 판정·변환·오류·창구를 파일로 나눔.

mod bom;
mod convert;
mod error;
mod window;

pub use bom::Encoding;
pub use bom::detect_encoding;
pub use error::UnsupportedEncoding;
pub use window::decode_bytes;
