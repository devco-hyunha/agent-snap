//! 재가리기 시험. 알고 있는 키·base_url이 저장·로그에 평문으로 남지 않음을 확인(AC 6 1차).

use snap_core::config::secret_string::SecretString;
use snap_core::locale::config::SECRET_REDACTED;
use snap_core::session::RecordRedactor;

#[test]
fn known_key_is_replaced_before_storage() {
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(SecretString::new("sk-testkey000000".to_owned()));

    let redacted = redactor.redact("키: sk-testkey000000 로 접속");

    assert!(
        !redacted.contains("sk-testkey000000"),
        "known key does not stay in the record"
    );
    assert!(
        redacted.contains(SECRET_REDACTED),
        "known key becomes the redacted mark"
    );
}

#[test]
fn known_base_url_is_replaced_before_storage() {
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(SecretString::new("http://example.test/v1".to_owned()));

    let redacted = redactor.redact("주소는 http://example.test/v1 입니다");

    assert!(
        !redacted.contains("http://example.test/v1"),
        "known base url does not stay in the record"
    );
}

#[test]
fn empty_secret_is_not_registered() {
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(SecretString::new(String::new()));

    let redacted = redactor.redact("평문 그대로");

    assert_eq!(
        redacted, "평문 그대로",
        "empty secret changes nothing in the record"
    );
}

#[test]
fn fresh_redactor_keeps_plain_text() {
    let redactor = RecordRedactor::new();

    let redacted = redactor.redact("도구 출력: 파일 3개를 찾았습니다");

    assert_eq!(
        redacted, "도구 출력: 파일 3개를 찾았습니다",
        "plain tool output passes through"
    );
}
