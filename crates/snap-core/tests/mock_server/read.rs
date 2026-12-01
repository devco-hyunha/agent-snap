//! 모의 서버 연결 창구 재료. 요청을 보내고 응답을 읽는 `RawClient`만 맡음.
//! 요청 원문 조립 재료(`request_line.rs`)를 써서 요청을 보냄.
//! 응답 머리 읽기는 `head/`, chunked 프래이밍 해체는 `frame/`가 맡음.

use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedReadHalf;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::time::timeout;

use crate::frame::ChunkRead;
use crate::frame::read_frame;
use crate::head::Head;
use crate::head::read_headers;
use crate::head::read_status_line;
use crate::request_line::request_text;

/// 모의 서버와 연결한 raw HTTP 1.1 창구. chunked 프래이밍을 풀어서 조각만 돌려줌.
pub(crate) struct RawClient {
    /// 쓰기 창구.
    writer: OwnedWriteHalf,

    /// 읽기 창구. 한 줄씩 읽기 위해 버퍼를 씀.
    reader: BufReader<OwnedReadHalf>,
}

impl RawClient {
    /// 서버에 연결함.
    pub(crate) async fn connect(address: SocketAddr) -> std::io::Result<Self> {
        let stream = TcpStream::connect(address).await?;
        let (reader, writer) = stream.into_split();
        Ok(Self {
            writer,
            reader: BufReader::new(reader),
        })
    }

    /// 요청을 보내고 응답 머리 부분을 읽음.
    pub(crate) async fn send(
        &mut self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> std::io::Result<Head> {
        let lines = request_text(method, path, headers, body);
        self.writer.write_all(lines.as_bytes()).await?;
        self.writer.flush().await?;
        let status = read_status_line(&mut self.reader).await?;
        let headers = read_headers(&mut self.reader).await?;
        Ok(Head { status, headers })
    }

    /// 쓰기 쪽을 닫아 연결 종료. 서버 쪽 정리 확인용.
    pub(crate) async fn shutdown(&mut self) -> std::io::Result<()> {
        self.writer.shutdown().await
    }

    /// 응답 본문 조각을 하나 읽음. 대기가 `wait`보다 길면 `Timeout`.
    pub(crate) async fn read_chunk(&mut self, wait: Duration) -> std::io::Result<ChunkRead> {
        match timeout(wait, read_frame(&mut self.reader)).await {
            Err(_) => Ok(ChunkRead::Timeout),
            Ok(Err(error)) => Err(error),
            Ok(Ok(frame)) => Ok(frame),
        }
    }
}
