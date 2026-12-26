//! 세션 라우트 본문 변환 시험. 요청 본문 해석과 응답 본문 모양.

use snap_core::server::session::body::address_body;
use snap_core::server::session::body::continue_body;
use snap_core::server::session::body::parse_continue_body;
use snap_core::server::session::body_types::BodyError;
use snap_core::session::ResumeResult;

#[test]
fn parses_project_path_body() {
    let body = parse_continue_body(r#"{ "project": "C:/work/demo" }"#).expect("test parses body");

    assert_eq!(body.project, "C:/work/demo");
}

#[test]
fn unparsable_body_is_rejected() {
    let got = parse_continue_body("{ broken").expect_err("test expects rejection");

    assert_eq!(got, BodyError::Unparsable);
}

#[test]
fn blank_project_is_rejected() {
    let got = parse_continue_body(r#"{ "project": "   " }"#).expect_err("test expects rejection");

    assert_eq!(got, BodyError::EmptyProject);
}

#[test]
fn missing_project_is_rejected() {
    let got = parse_continue_body("{}").expect_err("test expects rejection");

    assert_eq!(got, BodyError::Unparsable);
}

#[test]
fn address_body_carries_id() {
    let body = address_body("sess-1");

    assert_eq!(body.session_id, "sess-1");
}

#[test]
fn continue_body_carries_turns_and_skips() {
    let result = ResumeResult {
        turns: Vec::new(),
        skipped_reasons: vec!["건너뜀".to_owned()],
    };

    let body = continue_body("sess-1", &result);

    assert_eq!(body.session_id, "sess-1");
    assert_eq!(body.skipped_reasons, vec!["건너뜀"]);
}
