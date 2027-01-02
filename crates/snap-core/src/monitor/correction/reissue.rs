//! 재요청 요청 재조립. 끊기 표시가 선 뒤 새 요청을 만들어 서버로 다시 보냄.
//! 새 요청은 대화 기록 + 잘린 접두 + 교정 지시(반복 지적 포함)를 싣고, 범주별 전략은 설정에서 옴.

use crate::agent::Role;
use crate::config::MonitorStrategySettings;
use crate::llm::ChatMessage;
use crate::llm::ChatRequest;
use crate::monitor::correct::CorrectionStrategy;
use crate::monitor::correct::FallbackStrategy;
use crate::monitor::correct::category_strategy;
use crate::monitor::correct::continuation_plan;
use crate::monitor::correct::corrected_sampling;
use crate::monitor::correct::critique_message;
use crate::monitor::correct::regenerate_plan;
use crate::monitor::correct::repetition_penalty;
use crate::monitor::correct::strategy_without_continuation;
use crate::monitor::detect::DetectionCategory;
use crate::monitor::detect::DetectionHit;

/// 끊기 표시가 선 재요청 재료 하나. 첫 요청과 감지 결과를 함께 담음.
#[derive(Debug, Clone)]
pub struct ReissueRequest {
    /// 첫 요청 원본. 대화 기록은 이 값을 그대로 씀.
    pub base: ChatRequest,

    /// 끊기 표시를 세운 감지 결과. 접두·교정 지시 입력.
    pub hit: DetectionHit,

    /// 범주별 전략 설정. 전략 이름이 여기서 옴.
    pub strategy: MonitorStrategySettings,
}

/// 재요청 요청 하나를 만들어 반환.
/// 범주별 전략(설정)대로: 이어 쓰기 가능하면 깨끗한 접두 + 교정 지시, 미지원이면 폴백 전략.
#[must_use]
pub fn reissue_request(material: &ReissueRequest) -> ChatRequest {
    let strategy = category_strategy(material.hit.category, &material.strategy);
    let mut request = material.base.clone();
    match strategy {
        CorrectionStrategy::Continuation => {
            let plan = continuation_plan(&material.hit.evidence, &material.hit.signal, true);
            if plan.unsupported {
                fallback_request(&mut request, &material.hit, &material.strategy);
            } else {
                push_assistant(
                    &mut request,
                    &format!("{}{}", plan.prefix, plan.instruction),
                );
            }
        }
        CorrectionStrategy::Regenerate => {
            push_assistant(
                &mut request,
                &regenerate_plan(material.hit.category, material.hit.measured.as_deref())
                    .instruction,
            );
        }
        CorrectionStrategy::Sampling => {
            // 샘플링 조정: 온도·반복 벌점(`repetition_penalty`·`frequency_penalty`)을 조정해 재요청.
            push_assistant(
                &mut request,
                &regenerate_plan(material.hit.category, material.hit.measured.as_deref())
                    .instruction,
            );
            request.sampling = corrected_sampling(material.hit.category, &request.sampling);
            apply_repetition_penalties(&mut request, material.hit.category);
        }
        CorrectionStrategy::RepetitionCritique => {
            push_assistant(
                &mut request,
                &critique_message(&material.hit.evidence, material.hit.measured.as_deref()).content,
            );
        }
    }
    request
}

/// 이어 쓰기 미지원이면 범주별 폴백 전략대로 교정 지시를 붙임.
/// 언어 감시는 샘플링 조정(온도 낮추기), 그 밖 범주는 반복 지적 메시지를 붙임.
fn fallback_request(
    request: &mut ChatRequest,
    hit: &DetectionHit,
    _strategy: &MonitorStrategySettings,
) {
    match strategy_without_continuation(hit.category) {
        FallbackStrategy::Sampling => {
            // 샘플링 조정: 온도·반복 벌점을 조정해 재요청을 보냄.
            push_assistant(
                request,
                &regenerate_plan(hit.category, hit.measured.as_deref()).instruction,
            );
            request.sampling = corrected_sampling(hit.category, &request.sampling);
            apply_repetition_penalties(request, hit.category);
        }
        FallbackStrategy::Regenerate => {
            push_assistant(
                request,
                &critique_message(&hit.evidence, hit.measured.as_deref()).content,
            );
        }
    }
}

/// 어시스턴트 응답 자리에 본문 하나를 이어 붙임.
fn push_assistant(request: &mut ChatRequest, content: &str) {
    request
        .messages
        .push(ChatMessage::new(Role::Assistant.as_str(), content));
}

/// 반복 교정용 `repetition_penalty`·`frequency_penalty`를 `extra` 맵에 실배선.
fn apply_repetition_penalties(request: &mut ChatRequest, category: DetectionCategory) {
    let base = request
        .extra
        .as_ref()
        .and_then(|m| m.get("repetition_penalty"))
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(1.0);
    let penalty = repetition_penalty(category, base);
    if (penalty - base).abs() > f64::EPSILON {
        let extra = request.extra.get_or_insert_with(serde_json::Map::new);
        extra.insert(
            "repetition_penalty".to_owned(),
            serde_json::Value::from(penalty),
        );
        extra.insert(
            "frequency_penalty".to_owned(),
            serde_json::Value::from((penalty - 1.0).clamp(0.0, 2.0)),
        );
    }
}
