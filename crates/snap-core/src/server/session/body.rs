//! 세션 라우트 요청·응답 본문 변환. 내부 자료와 HTTP 본문 사이의 모양만 바꿈.
//! 필드 이름이 그대로 JSON 키가 됨(serde rename 상수는 못 쓰므로 키=필드 이름으로 맞춤).

use serde::Deserialize;
use serde::Serialize;

use crate::locale::server::SESSION_BODY_FAILED;
use crate::locale::server::SESSION_PROJECT_MISSING;
use crate::session::ResumeResult;
use crate::session::StoredTurn;

/// 이어 가기 요청 본문. 프로젝트 폴더 경로 한 칸만 받음.
#[derive(Debug, Deserialize)]
pub struct ContinueBody {
    /// 세션이 속한 프로젝트 폴더 경로 문자열.
    pub project: String,
}

/// 본문 해석 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyError {
    /// 본문을 json으로 해석하지 못함.
    Unparsable,

    /// 프로젝트 폴더 경로가 비어 있음.
    EmptyProject,
}

impl std::fmt::Display for BodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unparsable => write!(f, "{SESSION_BODY_FAILED}"),
            Self::EmptyProject => write!(f, "{SESSION_PROJECT_MISSING}"),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for BodyError {}

/// 텍스트를 이어 가기 본문으로 해석. 빈 프로젝트 경로는 거부.
pub fn parse_continue_body(text: &str) -> Result<ContinueBody, BodyError> {
    let body: ContinueBody = serde_json::from_str(text).map_err(|_| BodyError::Unparsable)?;
    if body.project.trim().is_empty() {
        return Err(BodyError::EmptyProject);
    }
    Ok(body)
}

/// 지목 응답 본문. 세션 ID 한 칸.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AddressResponseBody {
    /// 지목이 확정된 세션 ID.
    pub session_id: String,
}

/// 이어 가기 응답 본문. 세션 ID·턴 목록·건너뛴 줄 이유.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContinueResponseBody {
    /// 이어 간 세션 ID.
    pub session_id: String,

    /// 마지막 턴까지 조립된 턴 목록.
    pub turns: Vec<StoredTurn>,

    /// 건너뛴 줄의 이유 목록.
    pub skipped_reasons: Vec<String>,
}

/// 지목 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn address_body(session_id: &str) -> AddressResponseBody {
    AddressResponseBody {
        session_id: session_id.to_owned(),
    }
}

/// 이어 가기 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn continue_body(session_id: &str, result: &ResumeResult) -> ContinueResponseBody {
    ContinueResponseBody {
        session_id: session_id.to_owned(),
        turns: result.turns.clone(),
        skipped_reasons: result.skipped_reasons.clone(),
    }
}

/// 새 세션 생성 응답 본문. 세션 ID 한 칸.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CreateResponseBody {
    /// 새로 만든 세션 ID.
    pub session_id: String,
}

/// 턴 실행 응답 본문. 세션 ID·저장된 턴 한 건.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnResponseBody {
    /// 턴이 저장된 세션 ID.
    pub session_id: String,

    /// 실행이 끝나 저장한 턴 기록.
    pub turn: StoredTurn,
}

/// 생성 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn create_body(session_id: &str) -> CreateResponseBody {
    CreateResponseBody {
        session_id: session_id.to_owned(),
    }
}

/// 턴 실행 결과를 응답 본문으로 바꿈.
#[must_use]
pub fn turn_body(session_id: &str, turn: &StoredTurn) -> TurnResponseBody {
    TurnResponseBody {
        session_id: session_id.to_owned(),
        turn: turn.clone(),
    }
}
