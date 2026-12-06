//! 점검 결과 판단. 세션 재확인 결과를 상태 3구분과 wake 여부로 가름.
//! 목록 갱신(되살림·종료 표시)은 `list`가, 시각 계산은 `tick`이 맡고, 이 파일은 판단만 맡음.

use crate::tools::background::reading::SessionReading;
use crate::tools::background::result::compose;
use crate::tools::background::state::BackgroundEntry;
use crate::tools::background::state::BackgroundState;
use crate::tools::background::state::TransitionReason;

/// 점검 한 건의 판단 결과. 상태 전이·컨텍스트 결과·wake 여부를 한곳에 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckVerdict {
    /// 바꿀 상태.
    pub state: BackgroundState,

    /// 상태를 고른 이유.
    pub reason: TransitionReason,

    /// 컨텍스트에 넣을 결과 본문. 미종료 갱신이면 없음.
    pub result_text: Option<String>,

    /// 이번 점검에서 읽은 출력 합본(표준 출력+표준 오류).
    pub output: String,

    /// 종료 확인으로 wake를 즉시 발생시킬지.
    pub should_wake: bool,
}

/// 세션 재확인 결과와 등록 항목으로 판단을 만듦.
///
/// 종료 + 출력 완결이면 종료 코드·마지막 출력·표준 오류를 결과 하나로 만듦.
/// 미종료 + 출력 증가면 `실행 중`으로 되살리고 출력 증가분만 넘김.
/// 변화가 없으면 상태는 그대로 두고 결과도 넘기지 않음.
pub fn judge(entry: &BackgroundEntry, reading: &SessionReading) -> CheckVerdict {
    let total = reading.stdout.chars().count() + reading.stderr.chars().count();
    match reading.exit_code {
        Some(code) => CheckVerdict {
            state: BackgroundState::EndedUnknown,
            reason: TransitionReason::Rechecked,
            result_text: Some(compose(
                &entry.command,
                code,
                &reading.stdout,
                &reading.stderr,
            )),
            output: format!("{}{}", reading.stdout, reading.stderr),
            should_wake: true,
        },
        None if total == 0 => CheckVerdict {
            state: entry.state,
            reason: entry.reason,
            result_text: None,
            output: String::new(),
            should_wake: false,
        },
        None => CheckVerdict {
            state: BackgroundState::Running,
            reason: TransitionReason::Rechecked,
            result_text: None,
            output: format!("{}{}", reading.stdout, reading.stderr),
            should_wake: false,
        },
    }
}
