//! 에이전트 루프 입력 타입 자리. 필드만 담음. 조립 로직은 `prompt`·`chat_request`·`run`이 맡음.

use std::path::Path;
use std::path::PathBuf;

use crate::config::types::Sampling;
use crate::consts::agent::DEFAULT_AGENT_TEMPERATURE;
use crate::consts::agent::DEFAULT_MAX_TOOL_ROUNDS;

/// 루프가 따를 상한과 샘플링 값.
#[derive(Debug, Clone, Copy)]
pub struct LoopLimits {
    /// 도구 라운드 상한. 런 시작 시 0으로 리셋하는 카운터 기준.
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

/// 루프가 받는 값. 필드만 담음.
#[derive(Debug, Clone)]
pub struct LoopRequest {
    /// 서버에 보내는 모델 식별 값.
    pub model_id: String,

    /// 사용자 과제 원문. 그대로 메시지 기록에 넣음.
    pub task: String,

    /// 시스템 프롬프트 규범 본문.
    pub norms: String,

    /// AGENTS.md 원문. 03-5가 붙이기 전까지 없음.
    pub project_rules: Option<String>,

    /// 작업 폴더. 도구 실행 기준 경로.
    pub working_dir: PathBuf,

    /// 루프 상한과 샘플링 값.
    pub limits: LoopLimits,
}

impl LoopRequest {
    /// 기본 상한과 규범으로 루프 입력 만들기.
    pub fn new(model_id: &str, task: &str, norms: &str, working_dir: &Path) -> Self {
        Self {
            model_id: model_id.to_owned(),
            task: task.to_owned(),
            norms: norms.to_owned(),
            project_rules: None,
            working_dir: working_dir.to_path_buf(),
            limits: LoopLimits::default(),
        }
    }
}
