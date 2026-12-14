//! 커맨드 처리 판정. 응답 중인지와 커맨드 종류만으로 처리 방식을 정함.
//! 큐 보관은 `queue`, 표시 조립은 `notice`, 실행은 `dispatch_run`이 맡고 여기서는 판정만 함.

use crate::agent::chat::command::ClassifiedInput;
use crate::agent::chat::command::CommandKind;
use crate::agent::chat::command::SlashCommand;

/// 응답 중 커맨드 처리 판정. 실행·대기·거부를 한곳에서 정함.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusyVerdict {
    /// 조회성 커맨드라 지금 실행함.
    RunNow(SlashCommand),

    /// 다른 커맨드라 큐에 넣고 대기함을 표시함.
    Queue,

    /// 오타 커맨드라 대기 표시 없이 오타를 표시함.
    UnknownTypo,
}

/// 커맨드가 조회성인지 판단함. 목록·상태 확인처럼 대화가 바뀌지 않는 명령만 참.
#[must_use]
pub const fn is_inquiry(kind: &CommandKind) -> bool {
    matches!(
        kind,
        CommandKind::Models | CommandKind::Sessions | CommandKind::Help
    )
}

/// 응답 중 들어온 입력의 처리 판정. 조회성 커맨드만 즉시, 나머지는 대기.
#[must_use]
pub fn verdict_while_busy(busy: bool, input: &ClassifiedInput) -> Option<BusyVerdict> {
    if !busy {
        return None;
    }
    match input {
        ClassifiedInput::UserText => None,
        ClassifiedInput::Command(command) if is_inquiry(&command.kind) => {
            Some(BusyVerdict::RunNow(command.clone()))
        }
        ClassifiedInput::Command(_) => Some(BusyVerdict::Queue),
        ClassifiedInput::Unknown { .. } => Some(BusyVerdict::UnknownTypo),
    }
}
