//! 단발 실행 준비 실패 오류 타입. 모델 선택 실패와 자격 파일 실패를 함께 담음.

use crate::config::CredentialsError;
use crate::run::health_error::HealthError;
use crate::tools::RuleStoreError;
use thiserror::Error;

use crate::run::select_error::SelectError;

/// 단발 실행 준비 실패. 라이브러리가 쓰는 오류 타입.
#[derive(Debug, Error)]
pub enum RunOnceError {
    /// 모델 선택 실패.
    #[error(transparent)]
    Select(
        /// 모델 선택이 낸 오류.
        Box<SelectError>,
    ),

    /// 자격 파일을 읽거나 해석하지 못함. 파일 없음은 여기 없음(키 없는 경로로 감).
    #[error(transparent)]
    Credentials(
        /// 자격 읽기가 낸 오류.
        CredentialsError,
    ),

    /// 규칙 파일을 읽거나 해석하지 못함. 파일 없음은 여기 없음(빈 목록으로 감).
    #[error(transparent)]
    Rules(
        /// 규칙 읽기가 낸 오류.
        RuleStoreError,
    ),

    /// 헬스 대기가 시간 안에 못 끝났거나 취소됨.
    #[error(transparent)]
    Health(
        /// 헬스 대기가 낸 오류.
        HealthError,
    ),
}

impl From<SelectError> for RunOnceError {
    fn from(error: SelectError) -> Self {
        Self::Select(Box::new(error))
    }
}

impl From<CredentialsError> for RunOnceError {
    fn from(error: CredentialsError) -> Self {
        Self::Credentials(error)
    }
}

impl From<RuleStoreError> for RunOnceError {
    fn from(error: RuleStoreError) -> Self {
        Self::Rules(error)
    }
}

impl From<HealthError> for RunOnceError {
    fn from(error: HealthError) -> Self {
        Self::Health(error)
    }
}
