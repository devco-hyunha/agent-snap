//! 턴 결과 토큰·응답 텍스트·시각·창 크기·첨부 안내 추출 헬퍼.

use std::time::SystemTime;

use crate::agent::LoopOutcome;
use crate::config::types::Config;
use crate::server::session::turn_body_types::TurnRequestBody;
use crate::server::session::turn_run_types::TurnRunMaterials;

/// 선택된 모델의 창 한도. 찾지 못하면 설정 창 기본값으로 폴백함.
pub(super) fn selected_context_window(config: &Config, requested: Option<&str>) -> u64 {
    crate::run::select_model(config, requested).map_or_else(
        |_| crate::agent::chat::config_window(config),
        |t| t.model.context_window,
    )
}

/// 검증이 만든 미첨부 안내를 과제 문장 끝에 한 줄로 붙임. 안내가 없으면 원문 그대로.
#[must_use]
pub fn with_attachment_notice(task: &str, notice: &Option<String>) -> String {
    match notice {
        Some(text) => format!("{task}\n{text}"),
        None => task.to_owned(),
    }
}

/// 유닉스 초 현재 시각.
pub(super) fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// 결과에서 보여 줄 응답 본문. 정상 응답이면 내용, 그 밖은 빈 글자.
pub(super) fn answer_text(outcome: &LoopOutcome) -> String {
    match outcome {
        LoopOutcome::Answered(answer) => answer.content.clone(),
        _ => String::new(),
    }
}

/// 결과에서 생성 토큰 수. 서버가 안 주면 0.
pub(super) fn completion_tokens(outcome: &LoopOutcome) -> u64 {
    match outcome {
        LoopOutcome::Answered(answer) => answer.tokens_predicted.unwrap_or(0),
        _ => 0,
    }
}

/// 결과에서 캐시 적중 입력 토큰 수. 서버가 안 주면 0.
pub(super) fn cached_tokens(outcome: &LoopOutcome) -> u64 {
    match outcome {
        LoopOutcome::Answered(answer) => answer.cached_tokens.unwrap_or(0),
        _ => 0,
    }
}

/// 서버가 사용량을 주었는지. 정상이면 참.
pub(super) fn outcome_usage_known(outcome: &LoopOutcome) -> bool {
    matches!(outcome, LoopOutcome::Answered(_))
}

/// 턴에 쓴 모델 식별 값. 요청 모델 이름이 있으면 그 값, 없으면 설정 첫 모델.
pub(super) fn model_id(materials: &TurnRunMaterials<'_>, body: &TurnRequestBody) -> String {
    match &body.model {
        Some(name) => name.clone(),
        None => crate::run::select_first_target(materials.config)
            .map(|target| target.model.id.clone())
            .unwrap_or_default(),
    }
}
