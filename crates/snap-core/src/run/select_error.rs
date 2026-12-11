//! 모델 선택 실패 오류 타입. 실패 사실만 담고 문구 조합은 로케일이 정본.

use crate::locale::run::RUN_MODEL_CANDIDATES;
use crate::locale::run::RUN_MODEL_NOT_FOUND;
use thiserror::Error;

/// 모델 선택 실패. 라이브러리가 쓰는 오류 타입.
#[derive(Debug, Error)]
pub enum SelectError {
    /// 설정에 고를 모델이 하나도 없음. 문구 로케일이 정본.
    #[error("{0}")]
    Empty(&'static str),

    /// 지정한 이름이 목록에 없음. 지정한 이름과 후보 목록을 담음.
    #[error("{RUN_MODEL_NOT_FOUND}: {requested} / {RUN_MODEL_CANDIDATES}: {candidates:?}")]
    NotFound {
        /// 찾지 못한 모델 이름 원문.
        requested: String,

        /// 첫 엔드포인트 아래 후보 모델 이름 목록.
        candidates: Vec<String>,
    },
}
