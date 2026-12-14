//! 대화형 루프 입력 순환 조립. 한 줄 입력 → 커맨드 판정 → 큐·즉시 실행의 순서만 잇음.
//! 입력 판정(`interactive_input`), 커맨드 판정(`dispatch`), 취급 표시(`interactive_busy`),
//! 턴 실행(`interactive_turn_run`)은 정본이고 여기서는 부르는 순서만 맡음.

use crate::agent::chat::BusyHandling;
use crate::agent::chat::ClassifiedInput;
use crate::agent::chat::LoopState;
use crate::agent::chat::classify_input;
use crate::agent::chat::dispatch::verdict_while_busy;
use crate::agent::chat::interactive::handling_of;

/// 응답 중 취급 결과. 판정 결과가 없으면 없음(`None` 칸은 이 파일의 재료 종류).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusyStep {
    /// 조회성 커맨드라 지금 실행함(커맨드와 안내 문구).
    RunNow(crate::agent::chat::SlashCommand, String),

    /// 큐에 넣고 대기함을 표시함(대기 개수와 문구).
    Queued(usize, String),

    /// 오타 커맨드(오타 표시 문구).
    Typo(String),

    /// 취급할 커맨드 없음(일반 입력이거나 응답 중이 아님).
    Nothing,
}

/// 한 줄 입력을 취급 재료로 바꿈. 응답 중이면 커맨드 판정→취급 표시, 아니면 취급 없음.
#[must_use]
pub fn busy_step(state: &LoopState, line: &str) -> BusyStep {
    let classified = classify_input(line);
    match verdict_while_busy(state.busy, &classified) {
        Some(verdict) => {
            let queued_after = state.queue.len()
                + usize::from(matches!(verdict, crate::agent::chat::BusyVerdict::Queue));
            let unknown = unknown_name_of(&classified);
            match handling_of(verdict, queued_after, &unknown) {
                BusyHandling::RunNow(command, notice) => BusyStep::RunNow(command, notice),
                BusyHandling::Queued(count, notice) => BusyStep::Queued(count, notice),
                BusyHandling::Typo(notice) => BusyStep::Typo(notice),
            }
        }
        None => BusyStep::Nothing,
    }
}

/// 오타 표시에 쓸 쓴 이름. 오타가 아니면 빈 문자열.
fn unknown_name_of(classified: &ClassifiedInput) -> String {
    match classified {
        ClassifiedInput::Unknown { name } => name.clone(),
        _ => String::new(),
    }
}
