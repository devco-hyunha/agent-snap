//! 승인 결정 요청 본문 변환. 내부 자료와 HTTP 본문 사이의 모양만 바꿈.
//! 필드 이름이 그대로 JSON 키가 됨(세션 라우트 본문과 같은 방식).

use serde::Deserialize;

use crate::consts::server::APPROVAL_DECISION_ALLOW;
use crate::consts::server::APPROVAL_DECISION_ALLOW_PATTERN;
use crate::consts::server::APPROVAL_DECISION_ALLOW_SESSION;
use crate::consts::server::APPROVAL_DECISION_DENY;
use crate::locale::server::APPROVAL_BODY_FAILED;
use crate::locale::server::APPROVAL_DECISION_INVALID;
use crate::server::approval::types::BodyError;
use crate::server::approval::types::DecisionRequest;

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

/// 셸 체이닝·비밀 조각이 포함된 패턴은 영속 규칙 저장을 서버 측에서도 차단함(결정 111).
#[must_use]
pub fn is_safe_approval_pattern(pattern: &str) -> bool {
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lowered = trimmed.to_ascii_lowercase();
    let forbidden = [
        "&&",
        "||",
        ";",
        "|",
        "`",
        "$(",
        "sk-",
        "bearer ",
        "password=",
        ".env",
    ];
    !forbidden.iter().any(|token| lowered.contains(token))
}

/// 텍스트를 결정 요청 본문으로 해석. 결정 값이 4지 밖이거나 안전하지 않은 패턴이면 거부.
pub fn parse_decision_body(text: &str) -> Result<DecisionRequest, BodyError> {
    let body: DecisionBody = serde_json::from_str(text).map_err(|_| BodyError::Unparsable)?;
    if body.reject.is_some() {
        return Err(BodyError::Unparsable);
    }
    match body.decision.as_str() {
        APPROVAL_DECISION_ALLOW => Ok(DecisionRequest::Allow),
        APPROVAL_DECISION_ALLOW_SESSION => Ok(DecisionRequest::AllowSession),
        APPROVAL_DECISION_ALLOW_PATTERN => {
            if let Some(pattern) = &body.pattern
                && !is_safe_approval_pattern(pattern)
            {
                return Err(BodyError::InvalidDecision);
            }
            Ok(DecisionRequest::AllowPattern)
        }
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
