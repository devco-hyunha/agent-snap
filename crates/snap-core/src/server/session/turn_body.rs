//! 턴 라우트 요청 본문 해석. json 본문을 과제 문장·모델 이름·첨부 목록으로 옮김.

use crate::server::session::turn_body_types::TurnBodyError;
use crate::server::session::turn_body_types::TurnRequestBody;

/// 텍스트를 턴 요청 본문으로 해석. 빈 과제 문장은 거부.
pub fn parse_turn_body(text: &str) -> Result<TurnRequestBody, TurnBodyError> {
    let body: TurnRequestBody =
        serde_json::from_str(text).map_err(|_| TurnBodyError::Unparsable)?;
    if body.prompt.trim().is_empty() {
        return Err(TurnBodyError::EmptyPrompt);
    }
    Ok(body)
}
