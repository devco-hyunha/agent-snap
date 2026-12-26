//! 턴 요청 본문 타입. json 본문 모양과 실패 이유만 정의.

use serde::Deserialize;

use crate::locale::server::SESSION_BODY_FAILED;
use crate::locale::server::TURN_PROMPT_MISSING;
use crate::server::session::turn_attachment_types::AttachmentBody;

/// 턴 요청 본문. 과제 문장·모델 이름(선택)·첨부 목록(선택)을 받음.
#[derive(Debug, Deserialize)]
pub struct TurnRequestBody {
    /// 사용자 과제 문장.
    pub prompt: String,

    /// 쓸 모델 이름. 없으면 설정 첫 모델.
    #[serde(default)]
    pub model: Option<String>,

    /// 첨부 목록. turn에만 실고 큐에는 넣지 않음. 생략 가능.
    #[serde(default)]
    pub attachments: Vec<AttachmentBody>,
}

impl TurnRequestBody {
    /// 과제 문장·모델 이름으로 턴 본문을 만들고 첨부는 빈 목록으로 둠.
    #[must_use]
    pub fn new(prompt: &str, model: Option<String>) -> Self {
        Self {
            prompt: prompt.to_owned(),
            model,
            attachments: Vec::new(),
        }
    }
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
