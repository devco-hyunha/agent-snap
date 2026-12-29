//! 승인 결정 요청 본문 데이터 타입 및 오류 표시 구현.

use serde::Deserialize;

use crate::locale::server::APPROVAL_BODY_FAILED;
use crate::locale::server::APPROVAL_DECISION_INVALID;
use crate::server::approval::types::BodyError;

/// 결정 요청 본문. `decision` 4지 값과 선택 메모(`note`)·패턴(`pattern`)을 받음.
#[derive(Deserialize)]
pub struct DecisionBody {
    /// 결정 값 칸. `allow`·`allow_session`·`allow_pattern`·`deny`.
    pub decision: String,

    /// 거부 칸. 값이 있으면 결정 값과 함께 쓸 수 없음.
    #[serde(default)]
    pub reject: Option<String>,

    /// 거부 시 함께 전달하는 선택 피드백 메모.
    #[serde(default)]
    pub note: Option<String>,

    /// 영속 허용 시 사용자가 확인한 패턴 문자열.
    #[serde(default)]
    pub pattern: Option<String>,
}

/// 결정 요청 본문 해석 실패 문구. 로케일 상수만 씀.
impl std::fmt::Display for BodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unparsable => write!(f, "{APPROVAL_BODY_FAILED}"),
            Self::InvalidDecision => write!(f, "{APPROVAL_DECISION_INVALID}"),
        }
    }
}

/// 표준 오류 구현.
impl std::error::Error for BodyError {}
