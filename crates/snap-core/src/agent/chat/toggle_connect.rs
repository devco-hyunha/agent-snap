//! 2층 토글 연결. `resolve_toggle`을 호출해 지시 색인 켜짐 여부·출처를 정하고
//! 토글 상태 표시 문구를 조립함. 세션 강제 토글은 세션 층이 개입할 때만 씀.

use crate::agent::chat::notice::fill;
use crate::agent::instruction_index::toggle::resolve_toggle;
use crate::consts::instruction_index::toggle::TOGGLE_SOURCE_SESSION;
use crate::locale::chat::CHAT_INSTRUCTION_TOGGLE_OFF;
use crate::locale::chat::CHAT_INSTRUCTION_TOGGLE_ON;
use crate::locale::chat::CHAT_INSTRUCTION_TOGGLE_SOURCE_FILE;
use crate::locale::chat::CHAT_INSTRUCTION_TOGGLE_SOURCE_SESSION;
use crate::locale::chat::CHAT_INSTRUCTION_TOGGLE_STATE;

/// 토글 상태 표시 한 줄을 조립함. 켜짐 여부와 출처 층을 함께 보여 줌.
#[must_use]
pub fn toggle_state_text(enabled: bool, source: &str) -> String {
    let on_off = if enabled {
        CHAT_INSTRUCTION_TOGGLE_ON
    } else {
        CHAT_INSTRUCTION_TOGGLE_OFF
    };
    let source_text = if source == TOGGLE_SOURCE_SESSION {
        CHAT_INSTRUCTION_TOGGLE_SOURCE_SESSION
    } else {
        CHAT_INSTRUCTION_TOGGLE_SOURCE_FILE
    };
    fill(
        CHAT_INSTRUCTION_TOGGLE_STATE.as_str(),
        &[on_off.as_str(), source_text.as_str()],
    )
}

/// 세션 강제 토글을 반영한 켜짐 여부. 세션 층이 있으면 그것을, 없으면 파일 기본값.
#[must_use]
pub const fn toggle_enabled_for(session_override: Option<bool>) -> bool {
    resolve_toggle(session_override).enabled
}

/// 세션 강제 토글 출처 여부. 세션 층이 개입했는지.
#[must_use]
pub const fn is_session_overridden(session_override: Option<bool>) -> bool {
    session_override.is_some()
}
