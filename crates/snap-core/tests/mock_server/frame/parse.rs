//! chunked 프래이밍 해체 함수. 조각 크기와 데이터 읽기만 맡음.

use tokio::io::AsyncReadExt;
use tokio::io::BufReader;
use tokio::net::tcp::OwnedReadHalf;

use crate::head::read_line;

use super::r#type::ChunkRead;

/// chunked 프래이밍을 풀어서 데이터 조각만 돌려줌. 크기가 0이면 끝 표시.
pub(crate) async fn read_frame(
    reader: &mut BufReader<OwnedReadHalf>,
) -> std::io::Result<ChunkRead> {
    let size = read_hex_size(reader).await?;
    if size == 0 {
        return Ok(ChunkRead::End);
    }
    let mut bytes = vec![0u8; size];
    reader.read_exact(&mut bytes).await?;
    let mut trailer = [0u8; 2];
    reader.read_exact(&mut trailer).await?;
    Ok(ChunkRead::Chunk(bytes))
}

/// chunked 프래이밍의 조각 크기를 16진수로 읽음. 연결이 끝나면 0.
async fn read_hex_size(reader: &mut BufReader<OwnedReadHalf>) -> std::io::Result<usize> {
    let line = read_line(reader).await?;
    let size = usize::from_str_radix(line.trim(), 16).unwrap_or_default();
    Ok(size)
}
