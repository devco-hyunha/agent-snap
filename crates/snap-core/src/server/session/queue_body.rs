//! 지시 라우트 요청 본문 해석. json 본문을 지시 문장으로 옮김.

use serde::Deserialize;

use crate::locale::server::QUEUE_BODY_FAILED;
use crate::locale::server::QUEUE_MESSAGE_MISSING;

/// 지시 요청 본문. 중간 지시 문장 하나를 받음.
#[derive(Debug, Deserialize)]
pub struct QueueRequestBody {
    /// 사용자 중간 지시 문장.
    pub message: String,
}

/// 지시 본문 해석 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueueBodyError {
    /// 본문을 json으로 해석하지 못함.
    Unparsable,

    /// 지시 문장이 비어 있음.
    EmptyMessage,
}

impl std::fmt::Display for QueueBodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unparsable => write!(f, "{QUEUE_BODY_FAILED}"),
            Self::EmptyMessage => write!(f, "{QUEUE_MESSAGE_MISSING}"),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for QueueBodyError {}

/// 텍스트를 지시 요청 본문으로 해석. 빈 지시 문장은 거부.
pub fn parse_queue_body(text: &str) -> Result<QueueRequestBody, QueueBodyError> {
    let body: QueueRequestBody =
        serde_json::from_str(text).map_err(|_| QueueBodyError::Unparsable)?;
    if body.message.trim().is_empty() {
        return Err(QueueBodyError::EmptyMessage);
    }
    Ok(body)
}
