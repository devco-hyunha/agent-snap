//! 인코딩 판정 실패 상태. 값·파일 내용은 빼 둠.

use thiserror::Error;

use crate::jsonc::decode::bom::Encoding;
use crate::locale::jsonc::JSONC_ENCODING_UNSUPPORTED;

/// 인코딩 판정 실패 상태. 인코딩 이름만 밝힘.
#[derive(Debug, Error)]
#[error("{JSONC_ENCODING_UNSUPPORTED}: {}", .encoding.label())]
pub struct UnsupportedEncoding {
    /// 열지 못한 인코딩.
    pub encoding: Encoding,
}
