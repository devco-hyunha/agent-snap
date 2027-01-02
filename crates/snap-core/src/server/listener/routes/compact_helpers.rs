//! 수동 `/compact` 라우트용 LLM 요약 시도 및 `.snap/state.md` 기록 보조.

use crate::agent::RecordedMessage;
use crate::agent::chat::compact::PersistedCompactState;
use crate::agent::chat::compact::summarize_with_llm_or_fallback;
use crate::agent::chat::compact::template_summary_of;
use crate::run::SessionMaterials;
use crate::run::prepare_async;
use crate::server::listener::routes::state::AppState;
use crate::session::SessionState;
use crate::session::write_state;

/// 세션 설정으로 LLM 요약 호출을 시도하고 실패 시 폴백 요약 반환.
pub(super) async fn try_llm_summary(
    state: &AppState,
    messages: &[RecordedMessage],
    max_tokens: u64,
    state_block: Option<&str>,
) -> (String, bool) {
    let prepared = prepare_async(&SessionMaterials {
        config: &state.config,
        config_dir: &state.config_dir,
        working_dir: &state.project,
        model: None,
        auto_approve: false,
    })
    .await;
    if let Ok(session) = prepared {
        return summarize_with_llm_or_fallback(
            &session.bundle().client,
            &session.model_config().id,
            messages,
            max_tokens,
            state_block,
        )
        .await;
    }
    (template_summary_of(messages, max_tokens), false)
}

/// 압축 직후 `.snap/state.md` 임시 상태 문서 갱신.
pub(super) fn write_compact_state_doc(
    state: &AppState,
    window: u64,
    summary: String,
    persisted: &PersistedCompactState,
) {
    let model_name = state
        .config
        .endpoints
        .first()
        .and_then(|e| e.models.first())
        .map_or_else(|| "default".to_owned(), |m| m.name.clone());
    let _ = write_state(
        &state.project,
        &SessionState {
            model_name,
            context_window: window,
            summary,
            constraints: persisted
                .constraints
                .entries()
                .iter()
                .map(|e| e.text.clone())
                .collect(),
        },
    );
}
