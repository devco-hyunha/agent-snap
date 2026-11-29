//! 도구 등록 목록 실패 상태 자리. 이름만 밝히고 값은 미포함.

use thiserror::Error;

use crate::locale::tools::TOOL_NAME_DUPLICATE;

/// 등록 목록이 거부한 자리.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RegistryError {
    /// 같은 이름의 도구가 이미 등록됨. 이름만 담음.
    #[error("{TOOL_NAME_DUPLICATE}: {name}")]
    DuplicateName {
        /// 등록을 거부한 도구 이름.
        name: String,
    },
}
