//! 턴 라우트 요청 본문 해석. json 본문을 과제 문장·모델 이름으로 옮김.

use serde::Deserialize;

use crate::locale::server::SESSION_BODY_FAILED;
use crate::locale::server::TURN_PROMPT_MISSING;

/// 턴 요청 본문. 과제 문장과 모델 이름(선택)을 받음.
#[derive(Debug, Deserialize)]
pub struct TurnRequestBody {
    /// 사용자 과제 문장.
    pub prompt: String,

    /// 쓸 모델 이름. 없으면 설정 첫 모델.
    #[serde(default)]
    pub model: Option<String>,
}

/// 턴 본문 해석 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnBodyError {
    /// 본문을 json으로 해석하지 못함.
    Unparsable,

    /// 과제 문장이 비어 있음.
    EmptyPrompt,
}

impl std::fmt::Display for TurnBodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unparsable => write!(f, "{SESSION_BODY_FAILED}"),
            Self::EmptyPrompt => write!(f, "{TURN_PROMPT_MISSING}"),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for TurnBodyError {}

/// 텍스트를 턴 요청 본문으로 해석. 빈 과제 문장은 거부.
pub fn parse_turn_body(text: &str) -> Result<TurnRequestBody, TurnBodyError> {
    let body: TurnRequestBody =
        serde_json::from_str(text).map_err(|_| TurnBodyError::Unparsable)?;
    if body.prompt.trim().is_empty() {
        return Err(TurnBodyError::EmptyPrompt);
    }
    Ok(body)
}
