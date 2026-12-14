//! 대화형 루프의 응답 중 입력 취급. `dispatch` 판정 결과를 큐·즉시 실행·오타 표시 재료로 바꿈.
//! 판정 로직은 `dispatch` 정본을 쓰고, 여기서는 표시 재료 고르기만 맡음.

use crate::agent::chat::BusyVerdict;
use crate::agent::chat::SlashCommand;
use crate::agent::chat::notice::inquiry_now_text;
use crate::agent::chat::notice::queued_text;
use crate::agent::chat::notice::unknown_command_text;

/// 응답 중 입력 취급 결과. 실행·대기·오타 표시 중 하나만 고름.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusyHandling {
    /// 조회성 커맨드라 지금 실행함. 커맨드와 표시할 안내 문구를 함께 담음.
    RunNow(SlashCommand, String),

    /// 다른 커맨드라 큐에 넣고 대기함을 표시함. 대기 개수를 담은 문구를 함께 담음.
    Queued(usize, String),

    /// 오타 커맨드. 오타 표시 문구를 담아 바로 보여 줌.
    Typo(String),
}

/// 응답 중 판정 결과를 취급 재료로 바꿈. 오타는 쓴 이름과 후보 목록으로 표시 문구를 만듦.
#[must_use]
pub fn handling_of(verdict: BusyVerdict, queued_after: usize, unknown_name: &str) -> BusyHandling {
    match verdict {
        BusyVerdict::RunNow(command) => BusyHandling::RunNow(command, inquiry_now_text()),
        BusyVerdict::Queue => BusyHandling::Queued(queued_after, queued_text(queued_after)),
        BusyVerdict::UnknownTypo => {
            BusyHandling::Typo(unknown_command_text(unknown_name, &candidates()))
        }
    }
}

/// 오타 표시에 쓸 커맨드 후보 목록. 안내에 쓸 커맨드 이름만 담음(접두 없이).
#[must_use]
pub fn candidates() -> Vec<String> {
    vec![
        crate::consts::chat::MODELS_COMMAND.to_owned(),
        crate::consts::chat::SESSIONS_COMMAND.to_owned(),
        crate::consts::chat::HELP_COMMAND.to_owned(),
    ]
}
