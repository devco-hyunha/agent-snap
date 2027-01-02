//! 턴 요청 본문 타입. json 본문 모양과 실패 이유만 정의.

use serde::Deserialize;

use crate::locale::server::SESSION_BODY_FAILED;
use crate::locale::server::TURN_PROMPT_MISSING;
use crate::server::session::context_inject::ContextItem;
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

    /// 계획 모드 실행 여부(선택). `Some(true)`면 쓰기·명령 도구를 거부함.
    #[serde(default)]
    pub plan_mode: Option<bool>,

    /// 클라이언트 낙관적 사용자 메시지 대조용 식별자(선택).
    #[serde(default)]
    pub client_id: Option<String>,

    /// 프롬프트에 본문을 함께 주입할 작업 폴더 파일 상대 경로 목록(선택).
    #[serde(default)]
    pub context_files: Vec<String>,

    /// 프롬프트에 함께 주입할 다종 `@` 컨텍스트 항목 목록(선택).
    #[serde(default)]
    pub context_items: Vec<ContextItem>,
}

impl TurnRequestBody {
    /// 과제 문장·모델 이름으로 턴 본문을 만들고 첨부·계획 모드는 기본값으로 둠.
    #[must_use]
    pub fn new(prompt: &str, model: Option<String>) -> Self {
        Self {
            prompt: prompt.to_owned(),
            model,
            attachments: Vec::new(),
            plan_mode: None,
            client_id: None,
            context_files: Vec::new(),
            context_items: Vec::new(),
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
