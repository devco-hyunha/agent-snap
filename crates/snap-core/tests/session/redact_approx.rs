//! 어림 가리기 시험. 규칙(글자 16 이상+혼입, 접두 표식)으로 평문 잔여 없음 확인.

use snap_core::locale::config::SECRET_REDACTED;
use snap_core::session::append_log_line;
use snap_core::session::redact::RecordRedactor;

use crate::workspace::workspace;

#[test]
fn long_mixed_chunk_is_redacted() {
    let redactor = RecordRedactor::new();

    let redacted = redactor.redact("토큰 abcdefghij1234567890 끝");

    assert!(
        !redacted.contains("abcdefghij1234567890"),
        "long mixed chunk does not stay in the record"
    );
    assert!(
        redacted.contains(SECRET_REDACTED.as_str()),
        "long mixed chunk becomes the redacted mark"
    );
}

#[test]
fn sk_prefix_chunk_is_redacted() {
    let redactor = RecordRedactor::new();

    let redacted = redactor.redact("key sk-abc123");

    assert!(
        !redacted.contains("sk-abc123"),
        "sk- prefixed chunk does not stay in the record"
    );
}

#[test]
fn password_command_chunks_are_redacted() {
    let redactor = RecordRedactor::new();

    let redacted = redactor.redact("PGPASSWORD=hunter2secret git clone / sshpass -p pw git pull");

    assert!(
        !redacted.contains("hunter2secret"),
        "PGPASSWORD value does not stay in the record"
    );
    assert!(
        !redacted.contains("sshpass -p pw"),
        "sshpass password expression does not stay in the record"
    );
}

#[test]
fn plain_text_is_kept() {
    let redactor = RecordRedactor::new();

    let redacted = redactor.redact("git 1234567890123456");

    assert_eq!(
        redacted, "git 1234567890123456",
        "digits-only long chunk is not a secret"
    );
}

#[test]
fn multiline_text_keeps_line_structure() {
    let redactor = RecordRedactor::new();

    let redacted = redactor.redact("첫 줄\n둘째 토큰 z9z8z7z6z5z4z3z2z1\n셋째 줄");

    assert!(
        redacted.contains("첫 줄") && redacted.contains("셋째 줄"),
        "plain lines stay"
    );
    assert!(
        !redacted.contains("z9z8z7z6z5z4z3z2z1"),
        "mixed chunk line is redacted"
    );
}

#[test]
fn log_file_goes_through_the_same_redaction() {
    let workspace = workspace();
    let path = workspace.dir().join("session.log");
    let mut redactor = RecordRedactor::new();
    redactor.add_secret(snap_core::config::secret_string::SecretString::new(
        "sk-logkey0000000".to_owned(),
    ));

    append_log_line(&path, &redactor, "로그 키: sk-logkey0000000")
        .expect("append log line succeeds");

    let text = std::fs::read_to_string(&path).expect("test reads log file");
    assert!(
        !text.contains("sk-logkey0000000"),
        "log file has no plain secret"
    );
    assert!(
        text.contains(SECRET_REDACTED.as_str()),
        "log line is redacted"
    );
}
