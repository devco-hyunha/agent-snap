//! 승인 결정 요청 본문 변환. 내부 자료와 HTTP 본문 사이의 모양만 바꿈.

use crate::consts::server::APPROVAL_DECISION_ALLOW;
use crate::consts::server::APPROVAL_DECISION_ALLOW_PATTERN;
use crate::consts::server::APPROVAL_DECISION_ALLOW_SESSION;
use crate::consts::server::APPROVAL_DECISION_DENY;
pub use crate::server::approval::body_types::DecisionBody;
use crate::server::approval::types::BodyError;
use crate::server::approval::types::DecisionRequest;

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

/// 결정 요청 본문에서 거부 피드백 메모(`note`)를 추출. 비어 있으면 없음.
#[must_use]
pub fn parse_decision_note(text: &str) -> Option<String> {
    let body: DecisionBody = serde_json::from_str(text).ok()?;
    body.note
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}
