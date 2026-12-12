//! 응답 머리 읽기 함수. 상태 줄·헤더·한 줄 읽기만 맡음.

use tokio::io::AsyncBufReadExt;
use tokio::io::BufReader;
use tokio::net::tcp::OwnedReadHalf;

/// 상태 줄에서 상태 코드만 뽑음.
pub(crate) async fn read_status_line(
    reader: &mut BufReader<OwnedReadHalf>,
) -> std::io::Result<u16> {
    let line = read_line(reader).await?;
    let code = line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or_default();
    Ok(code)
}

/// 헤더 줄을 이름과 값으로 읽음. 빈 줄에서 끝남.
pub(crate) async fn read_headers(
    reader: &mut BufReader<OwnedReadHalf>,
) -> std::io::Result<Vec<(String, String)>> {
    let mut headers = Vec::new();
    loop {
        let line = read_line(reader).await?;
        if line.is_empty() {
            return Ok(headers);
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        headers.push((name.trim().to_owned(), value.trim().to_owned()));
    }
}

/// 개행으로 끝난 한 줄을 읽음. 연결이 끝나면 빈 문자열.
pub(crate) async fn read_line(reader: &mut BufReader<OwnedReadHalf>) -> std::io::Result<String> {
    let mut line = String::new();
    reader.read_line(&mut line).await?;
    Ok(line.trim_end().to_owned())
}
