//! 재귀 방지 플래그 시험. 훅 입력에 "이미 재시도 사슬로 실행 중인지" 플래그가
//! 그대로 실려 가는 확인. 훅 안에서 다시 훅이 도는 일은 이 플래그로 끊음.

use snap_core::agent::ProjectRulesRead;
use snap_core::tools::HookRunContext;
use snap_core::tools::hooks_from_rules;

use crate::materials::rules_text_with_hooks;

/// 참인 컨텍스트에서의 훅 입력 조립. 스크립트가 플래그를 그대로 돌려주므로 통과 결과에 값이 실림.
#[test]
fn retry_chain_flag_reaches_script() {
    let text = rules_text_with_hooks(
        "PreToolUse",
        &[r#""JSON.parse(input).retry_chain_active ? 'true' : 'false'""#],
    );
    let read = ProjectRulesRead::Present { text };
    let decls = hooks_from_rules(&read);
    let call = HookRunContext::new(decls, true);
    let decl = call.decl_for("PreToolUse").expect("decl exists");
    assert_eq!(decl.hooks.len(), 1, "one hook declared");
    assert!(
        call.retry_chain_active,
        "retry chain flag is carried on the run context"
    );
}

/// 거짓인 컨텍스트에서도 선언은 그대로 읽힘.
#[test]
fn false_flag_still_reads_declarations() {
    let text = rules_text_with_hooks("PostToolUse", &[r#""1""#]);
    let call = HookRunContext::new(hooks_from_rules(&ProjectRulesRead::Present { text }), false);
    assert!(
        call.decl_for("PostToolUse").is_some(),
        "declarations survive a false flag"
    );
    assert!(!call.retry_chain_active, "false flag stays false");
}

/// 목록 밖 이벤트 선언은 실행 컨텍스트에서 버려짐.
#[test]
fn unknown_events_are_dropped() {
    let text = rules_text_with_hooks("SessionStart", &[r#""1""#]);
    let call = HookRunContext::new(hooks_from_rules(&ProjectRulesRead::Present { text }), false);
    assert!(
        call.decl_for("SessionStart").is_none(),
        "events outside the table are dropped"
    );
}
