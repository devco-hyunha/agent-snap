//! `ui` 서브명령 인자 파싱 시험. 경로 생략·지정·여분 인자 거부를 확인.

#[path = "../src/main.rs"]
#[allow(dead_code)]
#[allow(unused_imports)]
mod main_bin;

use main_bin::parse_ui_args;

fn parse(args: &[&str]) -> Option<Option<String>> {
    let owned: Vec<String> = args.iter().map(|item| (*item).to_owned()).collect();
    parse_ui_args(&owned)
}

#[test]
fn ui_without_path_parses() {
    assert_eq!(parse(&["ui"]), Some(None));
}

#[test]
fn ui_with_path_parses() {
    assert_eq!(
        parse(&["ui", "./my-repo"]),
        Some(Some("./my-repo".to_owned()))
    );
}

#[test]
fn ui_with_extra_args_or_flag_is_rejected() {
    assert!(parse(&["ui", "a", "b"]).is_none());
    assert!(parse(&["ui", "--unknown"]).is_none());
    assert!(parse(&["run", "task"]).is_none());
}
