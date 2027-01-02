//! 턴 경계 저널 기록 및 `<snap_state>` 주입 보조.

use std::path::Path;

use crate::context::journal::JournalInput;
use crate::context::journal::JournalKind;
use crate::context::journal::JournalStore;
use crate::context::journal::JsonlJournalStore;
use crate::context::state_block::render_state_block;

/// 턴 시작 시 사용자 프롬프트를 세션 저널에 기록.
pub fn record_turn_prompt(working_dir: &Path, session_id: &str, turn: u32, prompt: &str) {
    let store = JsonlJournalStore::for_session(working_dir, session_id);
    let _ = store.append(JournalInput {
        turn,
        kind: JournalKind::Prompt,
        key: None,
        resolved: false,
        body: prompt.to_owned(),
    });
}

/// 세션 저널이 있으면 `<snap_state>` 블록을 렌더해 반환.
#[must_use]
pub fn state_block_supplement(
    working_dir: &Path,
    session_id: &str,
    current_turn: u32,
) -> Option<String> {
    let store = JsonlJournalStore::for_session(working_dir, session_id);
    let rows = store.load_all().ok()?;
    if rows.is_empty() {
        return None;
    }
    Some(render_state_block(session_id, &rows, current_turn))
}
