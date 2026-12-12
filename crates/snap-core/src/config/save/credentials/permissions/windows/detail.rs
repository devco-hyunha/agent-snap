//! Windows 권한 도구가 낸 짧은 실패 메시지. 도구 이름과 종료 코드를 조립함.

use std::process::Output;

/// 권한 도구 실패를 짧은 문자열로 만듦. 도구 이름·종료 코드·첫 줄만 둠.
pub(crate) fn tool_detail(name: &str, output: &Output) -> String {
    let code = output
        .status
        .code()
        .map(|value| value.to_string())
        .unwrap_or_else(|| "알 수 없음".to_owned());
    let first_line = String::from_utf8_lossy(&output.stderr)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_owned();
    if first_line.is_empty() {
        format!("{name} exit {code}")
    } else {
        format!("{name} exit {code}: {first_line}")
    }
}
