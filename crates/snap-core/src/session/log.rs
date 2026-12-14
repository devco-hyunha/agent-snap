//! 세션 로그 기록. 같은 가리기를 지난 텍스트만 파일에 남김.
//! 세션 저장과 다른 책임이라 파일로 나눔(변경 이유: 로그 기록 정책).

use std::io;
use std::path::Path;

use crate::session::redact::RecordRedactor;

/// 로그 텍스트를 가리긴 뒤 파일에 한 줄로 덧붙임. 파일이 없으면 새로 만듦.
pub fn append_log_line(path: &Path, redactor: &RecordRedactor, text: &str) -> io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{}", redactor.redact(text))
}
