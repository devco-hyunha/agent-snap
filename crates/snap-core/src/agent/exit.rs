//! 루프 종료 결과 조립. 전송 오류 매핑과 상한 도달 결과.

use crate::agent::detect::tool_unsupported_of;
use crate::agent::format::FormatState;
use crate::agent::outcome::LoopOutcome;
use crate::agent::record::MessageRecord;
use crate::llm::TransportError;

/// 전송 오류를 미지원 감지와 실패로 나누어 결과로 만듦.
pub(super) fn send_failure(
    error: TransportError,
    record: MessageRecord,
    state: &mut FormatState,
    rounds: u32,
) -> LoopOutcome {
    let switches = state.switches().to_vec();
    let Some(unsupported) = tool_unsupported_of(&error) else {
        return LoopOutcome::Failed {
            error,
            record,
            switches,
        };
    };
    state.on_unsupported_status(unsupported.code, rounds);
    LoopOutcome::Unsupported {
        error: unsupported,
        record,
        switches: state.switches().to_vec(),
    }
}

/// 상한 도달 결과.
pub(super) fn turn_limit(record: MessageRecord, state: &FormatState) -> LoopOutcome {
    LoopOutcome::TurnLimit {
        record,
        switches: state.switches().to_vec(),
    }
}
