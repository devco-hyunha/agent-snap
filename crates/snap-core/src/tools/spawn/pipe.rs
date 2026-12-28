//! 파이프 백그라운드 청크 읽기·상한 버퍼 관리.

use std::io::Read;
use std::sync::Arc;
use std::sync::Mutex;

use crate::consts::spawn::MAX_PIPE_CAPTURE_BYTES;
use crate::consts::spawn::PIPE_READ_CHUNK_BYTES;

/// 파이프를 백그라운드 스레드에서 읽어 공유 버퍼에 누적함. 상한 초과 출력은 drain해 자식이 막히지 않게 함.
pub(super) fn spawn_pipe_reader<S>(
    stream: Option<S>,
    buffer: Arc<Mutex<Vec<u8>>>,
) -> std::thread::JoinHandle<()>
where
    S: Read + Send + 'static,
{
    std::thread::spawn(move || {
        let Some(mut stream) = stream else {
            return;
        };
        let mut chunk = [0u8; PIPE_READ_CHUNK_BYTES];
        loop {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    if let Ok(mut guard) = buffer.lock() {
                        let remaining = MAX_PIPE_CAPTURE_BYTES.saturating_sub(guard.len());
                        if remaining > 0 {
                            guard.extend_from_slice(&chunk[..read.min(remaining)]);
                        }
                    }
                }
            }
        }
    })
}

/// 공유 버퍼의 현재 내용을 UTF-8 문자열로 복사함.
pub(super) fn snapshot_buffer(buffer: &Arc<Mutex<Vec<u8>>>) -> String {
    buffer
        .lock()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}
