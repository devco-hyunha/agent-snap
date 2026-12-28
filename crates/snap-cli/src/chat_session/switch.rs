//! 세션 전환·모델 교체 메서드.

use std::path::Path;

use snap_core::agent::chat::ModelSwitch;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::agent::chat::compact::history::record_from_turns;
use snap_core::agent::chat::handle_model_switch;
use snap_core::agent::chat::selection_keys;
use snap_core::agent::chat::switch_failed_text;
use snap_core::agent::chat::switch_notices;
use snap_core::agent::chat::template_summary_of;
use snap_core::config::Config;
use snap_core::locale::chat::CHAT_MODEL_SWITCHED;

use super::helpers::current_model_id;
use super::state::ChatSessionState;
use super::storage::load_existing_session;

impl ChatSessionState {
    /// 지정 세션 ID로 전환하고 저장된 대화 이력을 다시 불러옴.
    pub fn switch_session(&mut self, working_dir: &Path, id: &str) -> Result<String, String> {
        let (session_id, prior_turns) = load_existing_session(working_dir, id)?;
        self.session_id = session_id.clone();
        self.prior_turns = prior_turns;
        self.compact_state = AttemptState::new();
        self.constraint_registry = ConstraintRegistry::new();
        Ok(session_id)
    }

    /// 선택 키(`엔드포인트/모델`)로 현재 세션의 활성 모델을 교체함.
    pub fn switch_model(&mut self, config: &Config, key: &str) -> Result<Vec<String>, String> {
        let old_window = self.active_window;
        let current_id = current_model_id(config, self.active_model.as_deref());
        let mut switcher = ModelSwitch::new(&current_id, &current_id);
        if switcher.switch_to(config, key).is_err() {
            return Err(switch_failed_text(&selection_keys(config)));
        }
        let new_window = switcher.context_window();
        let record = record_from_turns(&self.prior_turns);
        let summary_of = |msgs: &_| template_summary_of(msgs, new_window);
        let handle = handle_model_switch(
            record.messages(),
            old_window,
            new_window,
            &mut self.compact_state,
            &mut self.constraint_registry,
            None,
            &summary_of,
        );
        self.active_model = Some(key.trim().to_owned());
        self.active_window = new_window;
        let mut notices = vec![CHAT_MODEL_SWITCHED.to_owned()];
        if handle.attempted {
            notices.extend(switch_notices(&handle, false));
        }
        Ok(notices)
    }
}
