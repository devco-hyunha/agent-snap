//! 승인 프롬프트 표시 조립. 03-6 표시 항목 3종(대상 원문·이유 한 줄·선택지)을 그대로 싣음.
//! 선택지 4지와 영속 저장은 04 콘솔 배치 이관분이라 이번 범위가 아니고, 표시 항목과 응답 수신만 맡음.

use crate::locale::chat::CHAT_APPROVAL_CHOICES_LABEL;
use crate::locale::chat::CHAT_APPROVAL_ONCE;
use crate::locale::chat::CHAT_APPROVAL_REASON_LABEL;
use crate::locale::chat::CHAT_APPROVAL_REJECT;
use crate::locale::chat::CHAT_APPROVAL_SESSION;
use crate::locale::chat::CHAT_APPROVAL_TITLE;
use crate::locale::chat::CHAT_APPROVAL_WORKING_DIR_LABEL;
use crate::locale::run::APPROVAL_ACTION_COMMAND;
use crate::tools::ApprovalAction;

/// 승인 프롬프트 표시 조각 묶음. 콘솔 배치는 호출부(실행 파일)가 맡음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalPrompt {
    /// 실행 대상 원문(명령 문자열).
    pub target: String,

    /// 승인 필요 이유 한 줄.
    pub reason: String,

    /// 선택지 목록. 순서가 그대로 표시 순서.
    pub choices: Vec<String>,

    /// 작업 폴더 원문.
    pub working_dir: String,
}

/// 확인 요청 동작 단위에서 표시 항목 3종을 조립함.
pub fn approval_prompt_of(action: &ApprovalAction) -> ApprovalPrompt {
    ApprovalPrompt {
        target: action.command.clone(),
        reason: action.description.clone(),
        working_dir: action.working_dir.clone(),
        choices: choices(),
    }
}

/// 선택지 목록. 로케일 키 순서대로 모음(한 번만·이번 세션은·거부).
fn choices() -> Vec<String> {
    vec![
        CHAT_APPROVAL_ONCE.to_owned(),
        CHAT_APPROVAL_SESSION.to_owned(),
        CHAT_APPROVAL_REJECT.to_owned(),
    ]
}

/// 승인 프롬프트를 사람이 읽는 여러 줄로 감쌈. 표시 항목 3종을 한곳에 모음.
pub fn approval_prompt_text(prompt: &ApprovalPrompt) -> String {
    let mut lines = vec![
        CHAT_APPROVAL_TITLE.to_owned(),
        format!("{}: {}", CHAT_APPROVAL_REASON_LABEL, prompt.reason),
        format!(
            "{}: {}",
            CHAT_APPROVAL_WORKING_DIR_LABEL, prompt.working_dir
        ),
        format!("{}: {}", APPROVAL_ACTION_COMMAND, prompt.target),
        format!("{}:", CHAT_APPROVAL_CHOICES_LABEL),
    ];
    for choice in &prompt.choices {
        lines.push(format!("- {choice}"));
    }
    lines.join("\n")
}
