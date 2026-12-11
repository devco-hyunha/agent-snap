//! `--verify` 플래그 파싱 시험. 검증 명령 원문 보존과 형식 불일치 거부를 확인.

#[path = "../src/main.rs"]
#[allow(dead_code)] // 시험에선 파싱 함수만 쓰고 나머지는 쓰지 않음
mod main_bin;

use main_bin::RunArgs;
use main_bin::parse_run_args;

/// 시험용 파싱 결과. 인자 문자열 목록을 파싱해 결과를 돌려줌.
fn parse(args: &[&str]) -> Option<RunArgs> {
    let owned: Vec<String> = args.iter().map(|item| (*item).to_owned()).collect();
    parse_run_args(&owned)
}

/// `--verify`가 있으면 과제와 검증 명령을 함께 뽑는지 확인.
#[test]
fn run_with_verify_keeps_command_verbatim() {
    let parsed = parse(&["run", "과제", "--verify", "  검증  명령  "]);

    let task = parsed.as_ref().map(|item| item.task.clone());
    let verify = parsed.as_ref().and_then(|item| item.verify.clone());
    assert_eq!(task, Some("과제".to_owned()));
    assert_eq!(
        verify,
        Some("  검증  명령  ".to_owned()),
        "verify command stays exactly as given"
    );
}

/// `--verify`가 없으면 검증 명령이 없는지 확인.
#[test]
fn run_without_verify_has_no_command() {
    let parsed = parse(&["run", "과제"]);

    assert!(parsed.is_some(), "run without verify still parses");
    assert_eq!(parsed.and_then(|item| item.verify), None);
}

/// `--verify` 뒤에 값이 없으면 형식 불일치로 없는지 확인.
#[test]
fn verify_without_value_yields_nothing() {
    let parsed = parse(&["run", "과제", "--verify"]);

    assert!(parsed.is_none(), "verify without value is rejected");
}

/// 검증 명령이 과제 대신 앞에 와도 뽑히는지 확인.
#[test]
fn verify_flag_before_task_still_parses() {
    let parsed = parse(&["run", "--verify", "검증명령", "과제"]);

    let task = parsed.as_ref().map(|item| item.task.clone());
    let verify = parsed.as_ref().and_then(|item| item.verify.clone());
    assert_eq!(task, Some("과제".to_owned()));
    assert_eq!(verify, Some("검증명령".to_owned()));
}

/// 과제 자리에 다른 플래그 형태 인자가 오면 없는지 확인.
#[test]
fn unknown_flag_as_task_yields_nothing() {
    let parsed = parse(&["run", "--other"]);

    assert!(parsed.is_none(), "unknown flag is rejected");
}
