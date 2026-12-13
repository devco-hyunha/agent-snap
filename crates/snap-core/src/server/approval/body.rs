//! 승인 결정 요청 본문 변환. 04-1 자료와 HTTP 본문 사이의 모양만 바꿈.
//! 필드 이름이 그대로 JSON 키가 됨(세션 라우트 본문과 같은 방식).

use serde::Deserialize;

use crate::consts::server::APPROVAL_DECISION_ALLOW;
use crate::consts::server::APPROVAL_DECISION_DENY;
use crate::locale::server::APPROVAL_BODY_FAILED;
use crate::locale::server::APPROVAL_DECISION_INVALID;
use crate::server::approval::types::BodyError;
use crate::server::approval::types::DecisionRequest;

/// 결정 요청 본문. `decision` 한 칸만 받고 그 밖 칸은 거부.
#[derive(Deserialize)]
pub struct DecisionBody {
    /// 결정 값 칸. `allow` 또는 `deny`.
    pub decision: String,

    /// 거부 칸. 값이 있으면 결정 값과 함께 쓸 수 없음.
    #[serde(default)]
    pub reject: Option<String>,
}

/// 텍스트를 결정 요청 본문으로 해석. 결정 값이 허락·거부가 아니면 거부.
pub fn parse_decision_body(text: &str) -> Result<DecisionRequest, BodyError> {
    let body: DecisionBody = serde_json::from_str(text).map_err(|_| BodyError::Unparsable)?;
    if body.reject.is_some() {
        return Err(BodyError::Unparsable);
    }
    match body.decision.as_str() {
        APPROVAL_DECISION_ALLOW => Ok(DecisionRequest::Allow),
        APPROVAL_DECISION_DENY => Ok(DecisionRequest::Deny),
        _ => Err(BodyError::InvalidDecision),
    }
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
