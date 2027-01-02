//! Prompt Caching 엔드포인트별 매핑·`cached_tokens` 파싱·비용/예산 계산 단위 시험.

use snap_core::config::types::Sampling;
use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::llm::EndpointKind;
use snap_core::llm::build_body_with_caching;
use snap_core::llm::parse_chunk;
use snap_core::session::ModelPricing;
use snap_core::session::compute_turn_cost;
use snap_core::session::is_over_budget;

fn sample_request() -> ChatRequest {
    ChatRequest {
        model_id: "test-model".to_owned(),
        messages: vec![ChatMessage::new("user", "hello")],
        tools: Vec::new(),
        sampling: Sampling {
            temperature: None,
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    }
}

#[test]
fn prompt_caching_maps_conservatively_per_endpoint_kind() {
    let req = sample_request();
    let openai = build_body_with_caching(&req, EndpointKind::Openai, Some(true), Some("sess-1"));
    assert_eq!(openai["prompt_cache_key"], "sess-1");
    assert!(openai.get("cache_control").is_none());

    let openrouter = build_body_with_caching(&req, EndpointKind::Openrouter, Some(true), None);
    assert_eq!(openrouter["cache_control"]["type"], "ephemeral");

    let llamacpp = build_body_with_caching(&req, EndpointKind::Llamacpp, Some(true), None);
    assert_eq!(llamacpp["cache_prompt"], true);

    for local in [
        EndpointKind::Ollama,
        EndpointKind::Vllm,
        EndpointKind::Lmstudio,
    ] {
        let body = build_body_with_caching(&req, local, Some(true), Some("sess-1"));
        assert!(body.get("prompt_cache_key").is_none());
        assert!(body.get("cache_control").is_none());
        assert!(body.get("cache_prompt").is_none());
    }
}

#[test]
fn usage_parses_cached_tokens_and_timings_fallback() {
    let openai_chunk = r#"{"choices":[],"usage":{"prompt_tokens":1000,"completion_tokens":100,"total_tokens":1100,"prompt_tokens_details":{"cached_tokens":800}}}"#;
    let parsed = parse_chunk(openai_chunk).unwrap();
    assert_eq!(parsed.usage.unwrap().cached_tokens, Some(800));

    let llama_chunk = r#"{"choices":[],"usage":{"prompt_tokens":500,"completion_tokens":50,"total_tokens":550},"timings":{"cache_n":400}}"#;
    let parsed_llama = parse_chunk(llama_chunk).unwrap();
    assert_eq!(parsed_llama.usage.unwrap().cached_tokens, Some(400));
}

#[test]
fn cost_and_budget_respect_pricing_and_ignore_local_free_models() {
    let free = ModelPricing::default();
    assert_eq!(compute_turn_cost(100_000, 50_000, 50_000, free), 0.0);
    assert!(!is_over_budget(0.0, free, Some(0.01)));

    let paid = ModelPricing {
        input_cost_per_1m: Some(2.0),
        output_cost_per_1m: Some(8.0),
        cached_input_cost_per_1m: Some(0.5),
    };
    let cost = compute_turn_cost(1_000_000, 500_000, 500_000, paid);
    // 500k uncached * 2/1M = 1.0, 500k cached * 0.5/1M = 0.25, 500k out * 8/1M = 4.0 => 5.25
    assert!((cost - 5.25).abs() < 1e-9);
    assert!(is_over_budget(cost, paid, Some(5.0)));
    assert!(!is_over_budget(cost, paid, Some(10.0)));
}
