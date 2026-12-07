//! 규칙 저장 실패. 값 대신 위치·이유만 밝힘.

use thiserror::Error;

use crate::locale::approval::RULES_SAVE_FAILED;
use crate::locale::approval::RULES_SAVE_READ_FAILED;
use crate::locale::approval::RULES_SAVE_SECRET_REJECTED;
use crate::locale::approval::RULES_SHAPE_REJECTED;

/// 규칙 저장·읽기 실패 상태.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RuleStoreError {
    /// 규칙 파일에 비밀 조각이 있어 저장을 거부함. 값은 미포함.
    #[error("{RULES_SAVE_SECRET_REJECTED}")]
    SecretRejected,

    /// 규칙 파일을 읽거나 쓰지 못함. 경로는 붙이지 않음(비밀 경로 노출 방지).
    #[error("{RULES_SAVE_FAILED}")]
    SaveFailed,

    /// 규칙 파일을 읽지 못함.
    #[error("{RULES_SAVE_READ_FAILED}")]
    ReadFailed,

    /// 규칙 파일 형식이 올바르지 않음. 행 내용은 미포함.
    #[error("{RULES_SHAPE_REJECTED}")]
    ShapeRejected,
}
