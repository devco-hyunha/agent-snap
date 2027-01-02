//! 세션 상태 보조 순수 함수. 모델 창 한도·계획 모드 판정·시각·응답 추출을 맡음.

use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use snap_core::agent::LoopOutcome;
use snap_core::agent::chat::config_window;
use snap_core::config::Config;
use snap_core::consts::plan_mode::PlanMode;
use snap_core::locale::plan_mode::PLAN_MODE_DISABLED;
use snap_core::locale::plan_mode::PLAN_MODE_ENABLED;
use snap_core::locale::plan_mode::PLAN_MODE_USAGE;
use snap_core::run::select_model;

/// `/plan` 인자에 따른 다음 계획 모드 상태 판정.
pub(super) fn next_plan_mode(current: PlanMode, argument: &str) -> Result<PlanMode, String> {
    match argument.trim().to_ascii_lowercase().as_str() {
        "" => Ok(match current {
            PlanMode::Off => PlanMode::On,
            PlanMode::On => PlanMode::Off,
        }),
        "on" => Ok(PlanMode::On),
        "off" => Ok(PlanMode::Off),
        _ => Err(PLAN_MODE_USAGE.to_owned()),
    }
}

/// 계획 모드 상태 안내 문구.
pub(super) fn plan_mode_notice(mode: PlanMode) -> &'static str {
    match mode {
        PlanMode::On => PLAN_MODE_ENABLED.as_str(),
        PlanMode::Off => PLAN_MODE_DISABLED.as_str(),
    }
}

/// 선택된 모델의 창 한도. 못 찾으면 설정 창 기본값.
pub(super) fn model_window(config: &Config, model: Option<&str>) -> u64 {
    select_model(config, model).map_or_else(|_| config_window(config), |t| t.model.context_window)
}

/// 현재 선택된 모델 식별 값. 못 찾으면 빈 문자열.
pub(super) fn current_model_id(config: &Config, model: Option<&str>) -> String {
    select_model(config, model)
        .map(|t| t.model.id.clone())
        .unwrap_or_default()
}

/// 유닉스 초 현재 시각.
pub(super) fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// 결과에서 보여 줄 응답 본문.
pub(super) fn answer_text(outcome: &LoopOutcome) -> String {
    match outcome {
        LoopOutcome::Answered(answer) => answer.content.clone(),
        _ => String::new(),
    }
}

/// 결과에서 생성 토큰 수.
pub(super) fn completion_tokens(outcome: &LoopOutcome) -> u64 {
    match outcome {
        LoopOutcome::Answered(answer) => answer.tokens_predicted.unwrap_or(0),
        _ => 0,
    }
}
