//! 세션 로그 쓰기 실패 구분. 값 대신 이유를 세션 문구로 밝힘. 이벤트 한 줄 형식은 형제 파일 `types`가 맡음.

use std::io;

use crate::locale::session::IO_FAILED;
use crate::locale::session::JSON_FAILED;

/// 세션 로그 쓰기 실패. 값 대신 이유를 세션 문구로 밝힘.
#[derive(Debug, thiserror::Error)]
pub enum SessionLogError {
    /// 로그 파일을 읽거나 쓰지 못함.
    #[error("{IO_FAILED}")]
    Io {
        /// 파일 동작 실패 원인.
        #[from]
        source: io::Error,
    },

    /// 로그 이벤트를 json로 바꾸지 못함.
    #[error("{JSON_FAILED}")]
    Json(#[from] serde_json::Error),
}
