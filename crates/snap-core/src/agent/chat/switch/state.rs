//! 대화 중 모델 교체 상태. 기록은 유지하고, 다음 요청부터 새 모델만 바뀜.
//! 교체 사실은 턴 기록의 모델 이름(`StoredTurn.model`)에 남고, 여기서는 현재 모델만 들고 다님.
//! 창 재계산 판정은 형제 파일 `window`, 뒤 처리 조립은 `assemble`이 맡음.

use crate::config::types::Config;
use crate::llm::SelectionError;
use crate::llm::find_target;
use crate::llm::parse_selection_key;
use crate::locale::chat::CHAT_MODEL_SWITCH_FAILED;

/// 대화 중 현재 모델과 교체 후보 목록.
/// 대화 기록(`MessageRecord`)은 여기서 건드리지 않음(교체로 기록이 끊기지 않음).
#[derive(Debug, Clone)]
pub struct ModelSwitch {
    /// 서버에 보내는 모델 식별 값(`models[].id`). 교체로 갱신됨.
    model_id: String,

    /// 표시용 모델 이름. 교체로 갱신됨.
    model_name: String,

    /// 현재 모델의 맥락 토큰 한도. 교체로 갱신됨.
    context_window: u64,
}

impl ModelSwitch {
    /// 첫 모델로 상태를 만듦. 창 한도는 설정 기본값.
    pub fn new(model_id: &str, model_name: &str) -> Self {
        Self {
            model_id: model_id.to_owned(),
            model_name: model_name.to_owned(),
            context_window: crate::consts::defaults::DEFAULT_CONTEXT_WINDOW,
        }
    }

    /// 다음 요청에 쓸 모델 식별 값.
    #[must_use]
    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    /// 표시용 현재 모델 이름.
    #[must_use]
    pub fn model_name(&self) -> &str {
        &self.model_name
    }

    /// 현재 모델의 맥락 토큰 한도. 창 재계산 판정에 씀.
    #[must_use]
    pub const fn context_window(&self) -> u64 {
        self.context_window
    }

    /// 선택 키(`엔드포인트이름/모델이름`)로 다음 요청 모델을 바꿈(`context_window`도 함께 갱신).
    /// 형식이 맞지 않거나 설정에 없으면 후보 목록을 담은 오류. 대화 기록은 그대로 둠.
    pub fn switch_to(&mut self, config: &Config, key: &str) -> Result<(), SelectionError> {
        let parsed = parse_selection_key(key)?;
        let target = find_target(config, &parsed)?;
        self.model_id = target.model.id.clone();
        self.model_name = target.model.name.clone();
        self.context_window = target.model.context_window;
        Ok(())
    }
}

/// 교체 실패 문구. 후보 모델 이름을 뒤에 붙임(선택 키 형식과 같은 표기).
#[must_use]
pub fn switch_failed_text(candidates: &[String]) -> String {
    format!("{CHAT_MODEL_SWITCH_FAILED}: {}", candidates.join(", "))
}

/// 설정 전체의 모델 선택 키 후보 목록. `엔드포인트이름/모델이름` 표기.
#[must_use]
pub fn selection_keys(config: &Config) -> Vec<String> {
    config
        .endpoints
        .iter()
        .flat_map(|endpoint| {
            endpoint
                .models
                .iter()
                .map(move |model| format!("{}{}{}", endpoint.name, '/', model.name))
        })
        .collect()
}
