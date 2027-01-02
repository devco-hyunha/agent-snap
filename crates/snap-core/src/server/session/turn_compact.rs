//! 서버 턴 경계 지시 색인 동기화·자동 LLM 압축·`.snap/state.md` 갱신 조립.

use std::path::Path;
use std::sync::OnceLock;

use crate::agent::chat::compact::compact_session_turns_with;
use crate::agent::chat::compact::load_compact_state;
use crate::agent::chat::compact::record_from_turns;
use crate::agent::chat::compact::save_compact_state;
use crate::agent::chat::compact::summarize_with_llm_or_fallback;
use crate::agent::chat::threshold_of;
use crate::agent::chat::threshold_reached;
use crate::config::types::Config;
use crate::context::IndexBoundarySync;
use crate::context::InstructionIndexBoard;
use crate::context::state_block_supplement;
use crate::llm::LlmClient;
use crate::server::stream::live_board::LiveBoard;
use crate::server::stream::live_contract::LiveEvent;
use crate::session::SessionState;
use crate::session::write_state;

static INDEX_BOARD: OnceLock<InstructionIndexBoard> = OnceLock::new();

/// 서버 런타임 공유 지시 파일 색인 보드 조회.
#[must_use]
pub fn runtime_index_board() -> &'static InstructionIndexBoard {
    INDEX_BOARD.get_or_init(InstructionIndexBoard::new)
}

/// 턴 요청 경계에서 지시 파일 색인 토글·변경 감지·재주입 판정 수행.
#[must_use]
pub fn sync_turn_index_boundary(
    working_dir: &Path,
    session_id: &str,
    instructions_present: bool,
) -> IndexBoundarySync {
    runtime_index_board().sync_boundary(working_dir, session_id, instructions_present)
}

/// 턴 임계치 도달 시 영속 상태·실제 LLM 요약·SJC·상태 문서 갱신·SSE 알림 수행.
#[allow(clippy::too_many_arguments)]
pub async fn run_auto_compact<C: LlmClient>(
    client: &C,
    model_name: &str,
    model_id: &str,
    working_dir: &Path,
    session_id: &str,
    config: &Config,
    context_window: u64,
    prior_turns: Vec<(String, String)>,
    current_instructions: Option<&str>,
    board: &LiveBoard,
) -> (Vec<(String, String)>, bool) {
    if prior_turns.is_empty() {
        return (prior_turns, false);
    }
    let record = record_from_turns(&prior_turns);
    let verdict = threshold_reached(record.messages(), context_window, &threshold_of(config));
    if !verdict.needed {
        return (prior_turns, false);
    }
    let before_turns = prior_turns.len();
    let target = verdict.effective_limit.min(context_window);
    let mut persisted = load_compact_state(working_dir, session_id);
    let state_block = state_block_supplement(working_dir, session_id, before_turns as u32);
    let (precomputed, summary_applied) = summarize_with_llm_or_fallback(
        client,
        model_id,
        record.messages(),
        target,
        state_block.as_deref(),
    )
    .await;
    let summarize = |_msgs: &[crate::agent::RecordedMessage]| precomputed.clone();
    let (next_turns, notices) = compact_session_turns_with(
        prior_turns,
        target,
        context_window,
        &mut persisted.attempts,
        &mut persisted.constraints,
        current_instructions,
        &summarize,
    );
    let _ = save_compact_state(working_dir, session_id, &persisted);
    let _ = write_state(
        working_dir,
        &SessionState {
            model_name: model_name.to_owned(),
            context_window,
            summary: precomputed,
            constraints: persisted
                .constraints
                .entries()
                .iter()
                .map(|e| e.text.clone())
                .collect(),
        },
    );
    if !notices.is_empty() {
        board.push(
            session_id,
            LiveEvent::CompactNotice {
                summary_applied,
                before_turns,
                after_turns: next_turns.len(),
                notices,
            },
        );
    }
    (next_turns, true)
}
