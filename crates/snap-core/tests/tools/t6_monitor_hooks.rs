//! 감시·교정 전략(`repetition_penalty`·CUSUM·사고 예산)·생명주기 훅 및 재귀 방지 시험.

use serde_json::json;
use snap_core::config::Config;
use snap_core::config::MonitorStrategySettings;
use snap_core::config::Sampling;
use snap_core::consts::hooks::HOOK_EVENT_SESSION_END;
use snap_core::consts::hooks::HOOK_EVENT_SESSION_START;
use snap_core::consts::hooks::HOOK_EVENT_STOP;
use snap_core::consts::hooks::HOOK_EVENT_USER_PROMPT_SUBMIT;
use snap_core::llm::ChatMessage;
use snap_core::llm::ChatRequest;
use snap_core::monitor::CusumRepetitionDetector;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::ReasoningBudgetGuard;
use snap_core::monitor::ReissueRequest;
use snap_core::monitor::reissue_request;
use snap_core::tools::Approval;
use snap_core::tools::BackgroundList;
use snap_core::tools::HookDecl;
use snap_core::tools::HookEntry;
use snap_core::tools::HookRunContext;
use snap_core::tools::ToolContext;
use snap_core::tools::run_hooks_for;
use tokio_util::sync::CancellationToken;

use crate::static_approver::StaticApprover;

#[test]
fn cusum_detector_and_reasoning_budget_guard_trigger_at_threshold() {
    let mut cusum = CusumRepetitionDetector::new(0.2, 1.0);
    assert!(!cusum.push_score(0.5));
    assert!(!cusum.push_score(0.5));
    assert!(!cusum.push_score(0.5));
    assert!(cusum.push_score(0.5));
    cusum.reset();
    assert!(!cusum.push_score(0.1));

    let mut budget = ReasoningBudgetGuard::new(10);
    assert!(!budget.record("12345"));
    assert!(!budget.record("67890"));
    assert!(budget.record("!"));
}

#[test]
fn sampling_reissue_wires_repetition_and_frequency_penalty() {
    let base = ChatRequest {
        model_id: "m1".to_owned(),
        messages: vec![ChatMessage::new("user", "hi")],
        tools: Vec::new(),
        sampling: Sampling {
            temperature: Some(0.5),
            top_p: None,
            max_tokens: None,
        },
        reasoning: None,
        extra: None,
    };
    let hit = DetectionHit {
        category: DetectionCategory::CharRepetition,
        rule: "repetition".to_owned(),
        evidence: "aaaa".to_owned(),
        signal: DetectionSignal::Free("repeat".to_owned()),
        measured: None,
    };
    let strategy = MonitorStrategySettings {
        repetition: "sampling".to_owned(),
        ..Default::default()
    };
    let reissued = reissue_request(&ReissueRequest {
        base,
        hit,
        strategy,
    });
    let extra = reissued.extra.expect("extra map populated");
    assert!(extra.get("repetition_penalty").is_some());
    assert!(extra.get("frequency_penalty").is_some());
}

#[tokio::test]
async fn hooks_register_five_events_and_block_recursive_stop_hook() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config: Config = serde_json::from_str("{}").expect("config");
    let approver = StaticApprover::new(Approval::Approved);
    let bg = BackgroundList::new();
    let ctx = ToolContext::new(
        dir.path(),
        dir.path(),
        &config,
        &approver,
        CancellationToken::new(),
        &bg,
    );

    let decls: Vec<HookDecl> = [
        HOOK_EVENT_SESSION_START,
        HOOK_EVENT_USER_PROMPT_SUBMIT,
        HOOK_EVENT_STOP,
        HOOK_EVENT_SESSION_END,
    ]
    .into_iter()
    .map(|ev| HookDecl {
        event: ev.to_owned(),
        hooks: vec![HookEntry {
            script: " 'ok' ".to_owned(),
            timeout_seconds: 5,
        }],
    })
    .collect();

    // 재시도 사슬 활성 시 Stop 훅은 재귀 방지로 실행되지 않고 빈 목록 반환.
    let recursive = HookRunContext::new(decls.clone(), true);
    assert!(recursive.decl_for(HOOK_EVENT_SESSION_START).is_some());
    assert!(recursive.decl_for(HOOK_EVENT_USER_PROMPT_SUBMIT).is_some());
    assert!(recursive.decl_for(HOOK_EVENT_STOP).is_some());
    assert!(recursive.decl_for(HOOK_EVENT_SESSION_END).is_some());
    let blocked = run_hooks_for(HOOK_EVENT_STOP, &recursive, "Stop", &json!({}), &ctx).await;
    assert!(blocked.is_empty());
}
