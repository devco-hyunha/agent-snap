//! `--model` 플래그 파싱 시험. 모델 이름 원문 보존과 형식 불일치 거부를 확인.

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

/// `--model`이 있으면 과제와 모델 이름을 함께 뽑는지 확인.
#[test]
fn run_with_model_keeps_name_verbatim() {
    let parsed = parse(&["run", "과제", "--model", "  모델 이름  "]);

    let task = parsed.as_ref().map(|item| item.task.clone());
    let model = parsed.as_ref().and_then(|item| item.model.clone());
    assert_eq!(task, Some("과제".to_owned()));
    assert_eq!(
        model,
        Some("  모델 이름  ".to_owned()),
        "model name stays exactly as given"
    );
}

/// `--model`이 없으면 모델 이름이 없는지 확인.
#[test]
fn run_without_model_has_no_name() {
    let parsed = parse(&["run", "과제"]);

    assert!(parsed.is_some(), "run without model still parses");
    assert_eq!(parsed.and_then(|item| item.model), None);
}

/// `--model` 뒤에 값이 없으면 형식 불일치로 없는지 확인.
#[test]
fn model_without_value_yields_nothing() {
    let parsed = parse(&["run", "과제", "--model"]);

    assert!(parsed.is_none(), "model without value is rejected");
}

/// 모델 이름이 과제와 함께 다른 순서로 와도 뽑히는지 확인.
#[test]
fn model_flag_before_task_still_parses() {
    let parsed = parse(&["run", "--model", "모델이름", "과제"]);

    let task = parsed.as_ref().map(|item| item.task.clone());
    let model = parsed.as_ref().and_then(|item| item.model.clone());
    assert_eq!(task, Some("과제".to_owned()));
    assert_eq!(model, Some("모델이름".to_owned()));
}

/// `--model`과 `--verify`가 함께 와도 둘 다 뽑히는지 확인.
#[test]
fn model_and_verify_together_parse() {
    let parsed = parse(&["run", "과제", "--model", "모델", "--verify", "검증"]);

    let model = parsed.as_ref().and_then(|item| item.model.clone());
    let verify = parsed.as_ref().and_then(|item| item.verify.clone());
    assert_eq!(model, Some("모델".to_owned()));
    assert_eq!(verify, Some("검증".to_owned()));
}
