//! `server` 서브명령 인자 파싱 시험. 진입 한 칸 뽑기와 거부 조건을 확인.

#[path = "../src/main.rs"]
#[allow(dead_code)] // 시험에선 파싱 함수만 쓰고 나머지는 쓰지 않음
#[allow(unused_imports)] // 시험이 쓰는 재수출 일부는 다른 시험 파일에서만 씀
mod main_bin;

use main_bin::parse_server_args;

/// 시험용 파싱. 인자 문자열 목록을 파싱해 결과를 돌려줌.
fn parse(args: &[&str]) -> Option<()> {
    let owned: Vec<String> = args.iter().map(|item| (*item).to_owned()).collect();
    parse_server_args(&owned)
}

/// `server` 한 칸만 있으면 뽑히는지 확인.
#[test]
fn server_subcommand_parses() {
    let parsed = parse(&["server"]);

    assert!(parsed.is_some(), "server alone parses");
}

/// 여분 인자가 있으면 거부인지 확인.
#[test]
fn server_with_extra_args_is_rejected() {
    let parsed = parse(&["server", "extra"]);

    assert!(parsed.is_none(), "server with extra args is rejected");
}

/// 다른 서브명령은 거부인지 확인.
#[test]
fn other_subcommand_is_rejected() {
    let parsed = parse(&["run", "과제"]);

    assert!(parsed.is_none(), "run is not the server subcommand");
}

/// 빈 인자는 거부인지 확인.
#[test]
fn empty_args_are_rejected() {
    let parsed = parse(&[]);

    assert!(parsed.is_none(), "empty args yield no subcommand");
}
