//! 모델 목록 형식·조회 오류 타입. 응답 원문·키·주소는 미포함.

use thiserror::Error;

use crate::llm::TransportError;
use crate::locale::models::MODELS_DATA_MISSING;
use crate::locale::models::MODELS_ID_NOT_STRING;

/// 모델 목록 형식 오류의 세부 사실.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelsFormatProblem {
    /// 최상위에 `data` 배열이 없음.
    DataMissing,

    /// `data` 항목의 `id`가 없거나 문자열이 아님.
    IdNotString {
        /// 형식 오류가 생긴 `data` 항목 번호(0부터).
        index: usize,
    },
}

impl std::fmt::Display for ModelsFormatProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DataMissing => f.write_str(MODELS_DATA_MISSING.as_str()),
            Self::IdNotString { index } => write!(f, "{MODELS_ID_NOT_STRING}: {index}"),
        }
    }
}

/// 모델 목록 응답 형식 오류.
#[derive(Debug, Error)]
#[error("{problem}")]
pub struct ModelsFormatError {
    /// 형식 실패 세부 사실.
    problem: ModelsFormatProblem,
}

impl ModelsFormatError {
    /// 세부 사실만으로 형식 오류 만들기.
    pub const fn new(problem: ModelsFormatProblem) -> Self {
        Self { problem }
    }

    /// 형식 실패 세부 사실.
    pub const fn problem(&self) -> ModelsFormatProblem {
        self.problem
    }
}

/// 모델 목록 조회 실패.
#[derive(Debug, Error)]
pub enum ModelsError {
    /// 응답 형식 오류.
    #[error(transparent)]
    Format(#[from] ModelsFormatError),

    /// 전송 오류. 상태 코드와 가린 요약만.
    #[error(transparent)]
    Transport(#[from] TransportError),
}
