//! 자격 파일 읽기 실패 상태. 경로만 밝히고 파일 값은 빼 둠.

use thiserror::Error;

use crate::locale::credentials::CREDENTIALS_ENCODING_FAILED;
use crate::locale::credentials::CREDENTIALS_FILE_NOT_FOUND;
use crate::locale::credentials::CREDENTIALS_PARSE_FAILED;
use crate::locale::credentials::CREDENTIALS_READ_FAILED;
use crate::locale::credentials::CREDENTIALS_TYPE_FAILED;

/// 자격 파일 읽기 실패 상태.
#[derive(Debug, Error)]
pub enum CredentialsError {
    /// 자격 파일이 없음.
    #[error("{CREDENTIALS_FILE_NOT_FOUND}: {path}")]
    MissingFile {
        /// 자격 파일 경로.
        path: String,
    },

    /// 자격 파일 읽기 실패.
    #[error("{CREDENTIALS_READ_FAILED}: {path}")]
    ReadFailed {
        /// 자격 파일 경로.
        path: String,
    },

    /// 인코딩을 정하지 못함. 인코딩 이름만 밝히고 값은 빼 둠.
    #[error("{CREDENTIALS_ENCODING_FAILED}: {path} ({encoding})")]
    EncodingFailed {
        /// 자격 파일 경로.
        path: String,
        /// 열지 못한 인코딩 이름.
        encoding: &'static str,
    },

    /// jsonc 해석 실패. 줄 번호만 밝히고 값·줄 내용은 빼 둠.
    #[error("{CREDENTIALS_PARSE_FAILED}: {path} line {line}")]
    ParseFailed {
        /// 자격 파일 경로.
        path: String,
        /// 오류가 생긴 줄 번호(1부터 시작).
        line: usize,
    },

    /// api_keys 구조 검증 실패.
    #[error("{CREDENTIALS_TYPE_FAILED}: {path}")]
    InvalidShape {
        /// 자격 파일 경로.
        path: String,
    },
}
