//! 모의 서버 요청 원문 조립 재료. raw HTTP 1.1 요청 줄을 만들기.
//! 응답 읽기 재료(`read.rs`)가 이 조립을 써서 요청을 보냄.

/// 요청 원문 조립. `Content-Length`를 항상 붙임.
pub(crate) fn request_text(
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> String {
    let mut lines = format!(
        "{method} {path} HTTP/1.1\r\ncontent-length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        lines.push_str(&format!("{name}: {value}\r\n"));
    }
    lines.push_str("host: mock\r\n\r\n");
    lines.push_str(body);
    lines
}
