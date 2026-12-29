//! 읽기 실패 보존. 새 읽기가 실패하면 마지막 정상본을 그대로 보존하고 실패를 표시.
//! "읽기 실패를 삭제로 취급하지 않음"(타 에이전트 도구 관행과 같은 원칙).

pub use crate::agent::instruction_index::types::LastGood;
use crate::agent::memory::body::BodyRead;

/// 새 읽기 결과를 받아 갱신한 보존 상태를 반환.
/// 성공하면 정상본을 갱신하고, 실패·없음이면 마지막 정상본을 그대로 보존함(`now_seconds`는 호출부 주입).
#[must_use]
pub fn keep_last_good(
    last_good: &LastGood,
    read: &BodyRead,
    now_seconds: u64,
) -> (LastGood, BodyRead) {
    match read {
        BodyRead::Present { text } => (
            LastGood {
                text: text.clone(),
                seconds: now_seconds,
            },
            read.clone(),
        ),
        // 실패·없음 모두 마지막 정상본은 건드리지 않음.
        BodyRead::Failed | BodyRead::Missing => (last_good.clone(), read.clone()),
    }
}
