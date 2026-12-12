//! JSONC 해석 실패 상태. 값·줄 내용은 빼 둠.

use thiserror::Error;

use crate::locale::jsonc::JSONC_PARSE_FAILED;
use crate::locale::jsonc::JSONC_ROOT_NOT_OBJECT;

/// JSONC 해석 실패 상태. 줄 번호만 밝히고 값·줄 내용은 빼 둠.
#[derive(Debug, Error)]
pub enum JsoncError {
    /// 문법 오류. 줄 번호만 밝힘.
    #[error("{JSONC_PARSE_FAILED}: line {line}")]
    Syntax {
        /// 오류가 생긴 줄 번호(1부터 시작).
        line: usize,
    },

    /// 최상위 값이 객체가 아님. 값은 빼 둠.
    #[error("{JSONC_ROOT_NOT_OBJECT}")]
    RootNotObject,
}

impl JsoncError {
    /// 오류가 생긴 줄 번호. 없으면 0.
    pub(crate) fn line(&self) -> usize {
        match self {
            Self::Syntax { line } => *line,
            Self::RootNotObject => 0,
        }
    }
}
