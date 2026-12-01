//! 도구 등록 목록 실패. 이름만 밝히고 값은 미포함.

use thiserror::Error;

use crate::locale::tools::TOOL_NAME_DUPLICATE;

/// 등록 목록이 거부한 오류.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RegistryError {
    /// 같은 이름의 도구가 이미 등록됨. 이름만 둠.
    #[error("{TOOL_NAME_DUPLICATE}: {name}")]
    DuplicateName {
        /// 등록을 거부한 도구 이름.
        name: String,
    },
}
