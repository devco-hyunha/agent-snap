//! 모델 교체 뒤 창 재계산 판정. 새 모델 `context_window`(결정 20)로 압축 필요 여부를 정함.
//! 더 작은 창이면 다음 요청 전에 미리 압축(리서치 질문 2 채택).

use crate::agent::types::RecordedMessage;
use crate::session::estimate_prompt_tokens;

/// 모델 교체 뒤 압축 필요 판정 결과. 창 변화와 압축 필요 여부를 함께 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchVerdict {
    /// 새 모델이 더 작은 창이면 참.
    pub shrunk: bool,

    /// 새 창 기준으로 지금 대화가 한도를 넘으면 참. 미리 압축 대상.
    pub over_new_window: bool,
}

/// 새 모델 창으로 임계값을 다시 계산함. 대화가 새 창을 넘으면 미리 압축이 필요.
#[must_use]
pub fn verdict_for(
    messages: &[RecordedMessage],
    old_window: u64,
    new_window: u64,
) -> SwitchVerdict {
    let tokens = estimate_prompt_tokens(
        &messages
            .iter()
            .map(|message| message.content.as_str())
            .collect::<Vec<&str>>(),
    );
    SwitchVerdict {
        shrunk: new_window < old_window,
        over_new_window: tokens > new_window,
    }
}

/// 미리 압축이 필요한 판정인지. 창이 줄었고 대화가 새 창을 넘을 때만 참.
#[must_use]
pub const fn precompact_needed(verdict: &SwitchVerdict) -> bool {
    verdict.shrunk && verdict.over_new_window
}
