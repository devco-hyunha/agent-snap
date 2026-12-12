//! 훅 타임아웃 거부 시험. 시간 상한 초과 시 그 호출만 거부되고 루프는 계속됨.

use snap_core::locale::hooks::HOOK_TIME_EXCEEDED;
use snap_core::tools::HookDenialKind;
use snap_core::tools::HookRun;
use snap_core::tools::run_hook_script;

/// 무한 루프 스크립트: 시간 상한을 넘겨 거부됨.
#[test]
fn looping_script_hits_time_limit() {
    let script = "var n = 0; while (true) { n = n + 1; } \"done\";";
    let run = run_hook_script(script, "{}", 1);
    assert_eq!(
        run,
        HookRun::Denied {
            reason: HOOK_TIME_EXCEEDED.to_owned(),
            kind: HookDenialKind::Timeout,
        },
        "loop script is denied on time limit"
    );
}

/// 시간 안에는 통과 결과 한 줄이 옴.
#[test]
fn short_script_passes() {
    let run = run_hook_script("\"ok\"", "{}", 30);
    assert_eq!(
        run,
        HookRun::Passed {
            summary: "ok".to_owned()
        },
        "short script passes"
    );
}

/// 결과 본문이 표식과 같으면 거부로 바뀜.
#[test]
fn deny_mark_turns_result_into_denial() {
    let run = run_hook_script("\"deny\"", "{}", 30);
    assert!(
        matches!(run, HookRun::Denied { .. }),
        "deny mark denies the hook: {run:?}"
    );
}

/// 표식 단어만 섞인 문장은 오탐 아님. 부분 일치는 통과.
#[test]
fn partial_deny_text_passes() {
    let run = run_hook_script("\"not denied yet\"", "{}", 30);
    assert!(
        matches!(run, HookRun::Passed { .. }),
        "text merely containing the mark passes: {run:?}"
    );
}

/// 입력 JSON의 전역 `input` 읽음. 재시도 사슬 플래그 동반 옴.
#[test]
fn script_reads_input_flag() {
    let input = r#"{"event":"PreToolUse","tool":"t","inputs":{},"retry_chain_active":true}"#;
    let script = "JSON.parse(input).retry_chain_active ? \"flag-on\" : \"flag-off\"";
    let run = run_hook_script(script, input, 30);
    assert_eq!(
        run,
        HookRun::Passed {
            summary: "flag-on".to_owned()
        },
        "script reads retry chain flag from input"
    );
}
