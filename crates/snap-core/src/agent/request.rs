//! 에이전트 루프 입력 타입.
//! 조립 로직은 `prompt`·`chat_request`·`round`에 둠.

use std::path::Path;
use std::path::PathBuf;

use crate::agent::format::ToolCallFormat;
use crate::agent::project::LayeredRules;
use crate::agent::project::ProjectRulesRead;
use crate::agent::project::assemble_rules;
use crate::agent::project::over_limit_notice;
use crate::config::types::Config;
use crate::config::types::ModelConfig;
use crate::config::types::Sampling;
use crate::consts::agent::DEFAULT_AGENT_TEMPERATURE;
use crate::consts::agent::DEFAULT_MAX_TOOL_ROUNDS;
use crate::llm::ReasoningEffort;

/// 루프가 따를 상한과 샘플링 값.
#[derive(Debug, Clone, Copy)]
pub struct LoopLimits {
    /// 도구 라운드 상한. 런 시작 때 카운터를 0으로 리셋.
    pub max_tool_rounds: u32,

    /// 요청에 실는 샘플링 값. 기본 온도는 0.
    pub sampling: Sampling,
}

impl Default for LoopLimits {
    /// 기본값은 반복 상한 8과 온도 0.
    fn default() -> Self {
        Self {
            max_tool_rounds: DEFAULT_MAX_TOOL_ROUNDS,
            sampling: Sampling {
                temperature: Some(DEFAULT_AGENT_TEMPERATURE),
                top_p: None,
                max_tokens: None,
            },
        }
    }
}

/// 루프 입력 필드.
#[derive(Debug, Clone)]
pub struct LoopRequest {
    /// 서버에 보내는 모델 식별 값.
    pub model_id: String,

    /// 사용자 과제 원문.
    pub task: String,

    /// 시스템 프롬프트 규범 본문.
    pub norms: String,

    /// AGENTS.md 원문. 없으면 비움.
    pub project_rules: Option<String>,

    /// AGENTS.md 읽기 표시. 파일 없음·읽기 실패·상한 초과일 때만 값.
    pub project_rules_notice: Option<String>,

    /// 도구 실행 기준 작업 폴더.
    pub working_dir: PathBuf,

    /// 루프 상한과 샘플링 값.
    pub limits: LoopLimits,

    /// 선언된 도구 호출 형식. `auto`일 때만 감지를 씀.
    pub tool_call_format: ToolCallFormat,

    /// 사용자 첨부 이미지 콘텐츠 블록 목록. 검증해 조립한 값이며 없으면 없음.
    pub attachments: Option<serde_json::Value>,

    /// 이전 턴 대화 이력 `(사용자 입력, 어시스턴트 응답)` 목록. 단발 실행은 비어 있음.
    pub prior_turns: Vec<(String, String)>,

    /// 메모리 색인·지시 파일 색인 등 선택적 보조 시스템 문맥. 없으면 비용 0.
    pub context_supplement: Option<String>,

    /// 모델별 생각 강도 설정. 없으면 본문에 싣지 않음.
    pub reasoning: Option<ReasoningEffort>,

    /// 모델별 추가 요청 필드(`extra`). 없으면 생략.
    pub extra: Option<serde_json::Map<String, serde_json::Value>>,
}

impl LoopRequest {
    /// 기본 상한과 규범으로 루프 입력 만들기. 형식 선언은 `openai` 기본.
    /// AGENTS.md 원문과 읽기 표시는 `project` 창구 결과를 채워 넣는 쪽에서 넘김. 첨부는 없음.
    pub fn new(model_id: &str, task: &str, norms: &str, working_dir: &Path) -> Self {
        Self {
            model_id: model_id.to_owned(),
            task: task.to_owned(),
            norms: norms.to_owned(),
            project_rules: None,
            project_rules_notice: None,
            working_dir: working_dir.to_path_buf(),
            limits: LoopLimits::default(),
            tool_call_format: ToolCallFormat::default(),
            attachments: None,
            prior_turns: Vec::new(),
            context_supplement: None,
            reasoning: None,
            extra: None,
        }
    }

    /// 선택된 모델 설정(`tool_call_form`·`sampling`·`max_tool_rounds`·`reasoning`·`extra`)을 루프 입력에 반영.
    pub fn apply_model_config(&mut self, config: &Config, model: &ModelConfig) {
        self.model_id = model.id.clone();
        self.tool_call_format = model.tool_call_form;
        if let Some(rounds) = model.max_tool_rounds {
            self.limits.max_tool_rounds = rounds;
        }
        if let Some(sampling) = model.sampling.or(config.sampling) {
            self.limits.sampling = sampling;
        }
        self.reasoning = model.reasoning.as_deref().and_then(ReasoningEffort::parse);
        self.extra = model.extra.clone();
    }

    /// 메모리 요약·지시 파일 색인 등 보조 시스템 문맥을 채움.
    pub fn set_context_supplement(&mut self, supplement: Option<String>) {
        self.context_supplement = supplement;
    }

    /// 이전 턴 대화 이력을 루프 입력에 채움.
    pub fn set_prior_turns(&mut self, turns: Vec<(String, String)>) {
        self.prior_turns = turns;
    }

    /// 검증·조립이 끝난 사용자 첨부 이미지 블록을 루프 입력에 채움.
    pub fn set_attachments(&mut self, attachments: Option<serde_json::Value>) {
        self.attachments = attachments;
    }

    /// AGENTS.md 읽기 결과를 루프 입력에 채움. 원문·표시를 함께 넣음.
    pub fn fill_project_rules(&mut self, read: &ProjectRulesRead) {
        self.project_rules = read.rules_text();
        self.project_rules_notice = read.notice_text();
    }

    /// 조상 방향 계층 AGENTS.md 합본 결과를 루프 입력에 채움.
    pub fn fill_layered_rules(&mut self, layers: &LayeredRules) {
        let notice = over_limit_notice(layers);
        self.project_rules = if notice.is_some() {
            None
        } else {
            assemble_rules(layers)
        };
        self.project_rules_notice = notice;
    }
}
