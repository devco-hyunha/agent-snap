//! `--auto-approve` 플래그 파싱 시험. 플래그 유무별 참/거짓과 기본값을 확인.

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

/// `--auto-approve`가 있으면 참인지 확인.
#[test]
fn auto_approve_flag_is_true() {
    let parsed = parse(&["run", "과제", "--auto-approve"]);
    assert!(parsed.is_some(), "run with auto-approve still parses");
    assert!(parsed.unwrap().auto_approve, "flag is true when present");
}

/// `--auto-approve`가 없으면 거짓(기본값)인지 확인.
#[test]
fn auto_approve_flag_defaults_false() {
    let parsed = parse(&["run", "과제"]);
    assert!(parsed.is_some(), "run without flag still parses");
    assert!(!parsed.unwrap().auto_approve, "flag defaults to false");
}

/// `--auto-approve`가 다른 플래그와 함께 와도 뽑히는지 확인.
#[test]
fn auto_approve_with_other_flags() {
    let parsed = parse(&["run", "과제", "--model", "모델", "--auto-approve"]);
    let result = parsed.expect("test parses with auto-approve and model");
    assert!(result.auto_approve, "flag is true alongside model");
    assert_eq!(result.model.as_deref(), Some("모델"));
}

/// 과제와 함께 `--auto-approve`가 앞에 와도 파싱되는지 확인.
#[test]
fn auto_approve_before_task_parses() {
    let parsed = parse(&["run", "--auto-approve", "과제"]);
    let result = parsed.expect("test parses with flag before task");
    assert!(result.auto_approve, "flag is true before task");
    assert_eq!(result.task, "과제");
}
