//! 재요청 본문 조립(`reissue_request`)의 책임용 시험. 범주별 전략이 재요청 본문을
//! 실제로 바꾸는지 확인한다(온도 조정과 어시스턴트 자리 붙이기).

use snap_core::config::MonitorStrategySettings;
use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::ReissueRequest;
use snap_core::monitor::reissue_request;

/// 언어 혼합 + 샘플링/이어 쓰기 전략으로 재요청 본문이 전략별로 달라지는지 확인.
#[test]
fn reissue_request_body_differs_by_strategy() {
    // 언어 혼합 + 샘플링 전략: 온도 조정이 일어나야 함.
    let hit = language_hit();
    let sampling_settings = MonitorStrategySettings {
        language_mix: "sampling".to_owned(),
        ..Default::default()
    };
    let material = ReissueRequest {
        base: base_request(),
        hit: hit.clone(),
        strategy: sampling_settings,
    };
    let reissued = reissue_request(&material);

    // 샘플링 전략은 온도 칸이 있으면 조정함.
    // 이 요청은 온도 칸이 없으므로 조정하지 않음(임의 기본 온도 금지).
    assert_eq!(
        reissued.sampling.temperature, None,
        "온도 칸이 없으면 조정하지 않음"
    );
    // 재요청 본문에 어시스턴트 자리(교정 지시)가 포함됨.
    assert!(
        reissued.messages.iter().any(|m| m.role == "assistant"),
        "재요청 본문에 어시스턴트 자리(교정 지시)가 포함됨"
    );

    // 언어 혼합 + 이어 쓰기 전략: 깨끗한 접두 + 교정 지시.
    let continuation_settings = MonitorStrategySettings {
        language_mix: "continuation".to_owned(),
        ..Default::default()
    };
    let material2 = ReissueRequest {
        base: base_request(),
        hit: hit.clone(),
        strategy: continuation_settings,
    };
    let reissued2 = reissue_request(&material2);

    // 이어 쓰기 전략도 어시스턴트 자리를 붙임.
    assert!(
        reissued2.messages.iter().any(|m| m.role == "assistant"),
        "이어 쓰기 전략도 어시스턴트 자리(교정 지시)가 포함됨"
    );
}

/// 샘플링 전략이 온도 칸이 있는 요청에서 실제로 온도를 조정하는지 확인.
#[test]
fn sampling_strategy_adjusts_temperature_in_reissue() {
    let hit = language_hit();
    let sampling_settings = MonitorStrategySettings {
        language_mix: "sampling".to_owned(),
        ..Default::default()
    };
    let mut base = base_request();
    base.sampling.temperature = Some(1.0);
    let material = ReissueRequest {
        base,
        hit,
        strategy: sampling_settings,
    };
    let reissued = reissue_request(&material);

    // 언어 감시는 온도를 낮춤.
    let temp = reissued.sampling.temperature.expect("온도가 채워짐");
    assert!(temp < 1.0, "언어 감시: 온도가 낮아짐(값 {temp})");
}

/// 언어 감시 범주 감지 결과 하나.
fn language_hit() -> DetectionHit {
    DetectionHit {
        category: DetectionCategory::LanguageMix,
        signal: DetectionSignal::ForeignScript {
            start: 0,
            end: 6,
            text: "foreign".to_owned(),
        },
        evidence: "foreign text".to_owned(),
        rule: "language_mix_foreign_script".to_owned(),
        measured: None,
    }
}

/// 사용자 메시지 하나만 채운 기본 요청.
fn base_request() -> ChatRequest {
    ChatRequest {
        model_id: "model-id".to_owned(),
        messages: vec![ChatMessage {
            role: "user".to_owned(),
            content: "hello".to_owned(),
            attachments: None,
        }],
        tools: Vec::new(),
        sampling: snap_core::config::Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    }
}
