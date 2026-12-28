//! 대화형 CLI 세션 상태 타입과 기본 전이 메서드.

use std::path::Path;

use snap_core::agent::LoopOutcome;
use snap_core::agent::chat::compact::attempts::AttemptState;
use snap_core::agent::chat::compact::constraints::ConstraintRegistry;
use snap_core::config::Config;
use snap_core::consts::plan_mode::PlanMode;

use super::helpers::model_window;
use super::helpers::next_plan_mode;
use super::helpers::plan_mode_notice;
use super::storage::open_session_files;
use super::storage::persist_turn;

/// 대화형 CLI 세션 한 건의 상태 묶음.
pub struct ChatSessionState {
    /// 현재 활성 세션 ID.
    pub session_id: String,
    /// 현재 세션의 누적 `(사용자 입력, 어시스턴트 응답)` 이력.
    pub prior_turns: Vec<(String, String)>,
    /// 현재 활성 모델 이름 또는 선택 키. 없으면 설정 첫 모델.
    pub active_model: Option<String>,
    /// 현재 활성 모델의 맥락 창 한도.
    pub active_window: u64,
    /// `/compact` 반복 제어 상태.
    pub compact_state: AttemptState,
    /// `/compact` 제약 레지스트리.
    pub constraint_registry: ConstraintRegistry,
    /// 현재 세션의 계획 모드 상태.
    pub plan_mode: PlanMode,
}

impl ChatSessionState {
    /// 새 세션을 만들거나 `--resume`으로 기존 세션을 불러옴.
    pub fn open(
        working_dir: &Path,
        resume: Option<&str>,
        model: Option<&str>,
        config: &Config,
    ) -> Result<Self, String> {
        let (session_id, prior_turns) = open_session_files(working_dir, resume)?;
        Ok(Self {
            session_id,
            prior_turns,
            active_model: model.map(ToOwned::to_owned),
            active_window: model_window(config, model),
            compact_state: AttemptState::new(),
            constraint_registry: ConstraintRegistry::new(),
            plan_mode: PlanMode::Off,
        })
    }

    /// `/plan` 인자(`""`·`on`·`off`)에 따라 계획 모드를 토글하거나 설정함.
    pub fn set_plan_mode(&mut self, argument: &str) -> Result<String, String> {
        let next = next_plan_mode(self.plan_mode, argument)?;
        self.plan_mode = next;
        Ok(plan_mode_notice(next).to_owned())
    }

    /// 턴 결과를 `.snap/sessions/`에 기록하고 메모리 이력에 이어 붙임.
    pub fn record_turn(
        &mut self,
        working_dir: &Path,
        outcome: &LoopOutcome,
        user_input: &str,
        config: &Config,
    ) -> Result<(), String> {
        let pair = persist_turn(
            working_dir,
            &self.session_id,
            self.prior_turns.len() as u64 + 1,
            outcome,
            user_input,
            config,
            self.active_model.as_deref(),
        )?;
        self.prior_turns.push(pair);
        Ok(())
    }
}
