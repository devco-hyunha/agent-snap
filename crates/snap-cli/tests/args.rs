//! 단발 실행 인자 파싱 시험. `run` 서브명령과 과제 원문 보존을 확인.
//! 파싱 함수는 바이너리 모듈(`main`)을 경로나열로 읽어 재사용함.

#[path = "../src/main.rs"]
#[allow(dead_code)] // 시험에선 파싱 함수만 쓰고 나머지는 쓰지 않음
mod main_bin;

use main_bin::RunArgs;
use main_bin::parse_run_args;

/// 시험용 파싱 결과. 과제 원문과 검증 명령을 한묶음으로 접근.
fn parse(args: &[&str]) -> Option<RunArgs> {
    let owned: Vec<String> = args.iter().map(|item| (*item).to_owned()).collect();
    parse_run_args(&owned)
}

/// 인자가 비어 있으면 `run` 서브명령을 못 뽑는지 확인.
#[test]
fn empty_args_have_no_run_subcommand() {
    let parsed = parse(&[]);

    assert!(parsed.is_none(), "empty args yield no task");
}

/// `run` 뒤에 과제 원문이 오면 그대로 뽑는지 확인.
#[test]
fn run_subcommand_keeps_task_verbatim() {
    let parsed = parse(&["run", "  과제  원문  "]);

    assert_eq!(
        parsed.map(|item| item.task),
        Some("  과제  원문  ".to_owned()),
        "task text stays exactly as given"
    );
}

/// `run` 뒤에 과제 원문이 없으면 없는지 확인.
#[test]
fn run_without_task_yields_nothing() {
    let parsed = parse(&["run"]);

    assert!(parsed.is_none(), "run without task yields nothing");
}

/// `run`이 아닌 서브명령은 못 뽑는지 확인.
#[test]
fn other_subcommand_yields_nothing() {
    let parsed = parse(&["other", "과제"]);

    assert!(parsed.is_none(), "other subcommand yields nothing");
}

/// 설정 파일이 없으면 읽기가 실패하는지 확인(종료 코드 1 경로의 입력 조건).
#[test]
fn missing_config_file_reads_as_error() {
    let dir = std::env::temp_dir().join("snap-cli-no-such-dir");

    let result = snap_core::config::read_config(&dir);

    assert!(
        result.is_err(),
        "config read fails when the config file is missing"
    );
}

/// `--plan` 플래그 파싱 확인. 기본 거짓, 지정 시 참.
#[test]
fn run_plan_flag_parses() {
    let off = parse(&["run", "과제"]).expect("valid run args");
    assert!(!off.plan);

    let on = parse(&["run", "--plan", "과제"]).expect("valid run args with plan");
    assert!(on.plan);
    assert_eq!(on.task, "과제");
}
