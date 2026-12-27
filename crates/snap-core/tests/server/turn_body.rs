//! 턴 라우트 본문 해석 시험. json→과제 문장·모델 이름, 빈 과제·형식 오류 거부.

use snap_core::server::session::turn_body::parse_turn_body;
use snap_core::server::session::turn_body_types::TurnBodyError;

/// 정상 본문: 과제 문장과 모델 이름이 그대로 읽힘.
#[test]
fn parse_accepts_prompt_and_model() {
    let body = parse_turn_body(r#"{"prompt":"과제","model":"m1"}"#).expect("parse succeeds");

    assert_eq!(body.prompt, "과제");
    assert_eq!(body.model.as_deref(), Some("m1"));
}

/// 모델 이름 생략: 선택 칸이므로 없음으로 읽힘.
#[test]
fn parse_accepts_prompt_without_model() {
    let body = parse_turn_body(r#"{"prompt":"과제"}"#).expect("parse succeeds");

    assert_eq!(body.prompt, "과제");
    assert_eq!(body.model, None);
}

/// 빈 과제 문장: 거부.
#[test]
fn parse_rejects_empty_prompt() {
    let error = parse_turn_body(r#"{"prompt":"   "}"#).expect_err("empty prompt rejected");

    assert_eq!(error, TurnBodyError::EmptyPrompt);
}

/// json 형식 오류: 거부.
#[test]
fn parse_rejects_unparsable_text() {
    let error = parse_turn_body("not json").expect_err("bad text rejected");

    assert_eq!(error, TurnBodyError::Unparsable);
}
