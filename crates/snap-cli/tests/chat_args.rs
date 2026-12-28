//! `chat` 서브명령 인자 파싱 시험. `--model`·`--resume`·`--auto-approve` 확인.
#![allow(clippy::expect_used)]

#[path = "../src/chat_args.rs"]
#[allow(dead_code)]
mod chat_args;

use chat_args::parse_chat_args;

fn parse(args: &[&str]) -> Option<chat_args::ChatArgs> {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    parse_chat_args(&owned)
}

#[test]
fn parses_chat_with_resume_model_and_auto_approve() {
    let parsed = parse(&[
        "chat",
        "--model",
        "qwen",
        "--resume",
        "sess-1",
        "--auto-approve",
    ])
    .expect("valid chat args");
    assert_eq!(parsed.model.as_deref(), Some("qwen"));
    assert_eq!(parsed.resume.as_deref(), Some("sess-1"));
    assert!(parsed.auto_approve);
}

#[test]
fn rejects_resume_without_id_and_unknown_flags() {
    assert!(parse(&["chat", "--resume"]).is_none());
    assert!(parse(&["chat", "--unknown"]).is_none());
    assert!(parse(&["run", "task"]).is_none());
}
