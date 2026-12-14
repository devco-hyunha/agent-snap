//! 3단계 본문 온디맨드 로드. 색인이 가리킨 파일 하나만 필요할 때 읽음.
//! 스캔·목록 나열은 하지 않음(메모리 본문의 `agent/memory/body`와 같은 관례, 대상은 지시 파일).

use std::io::ErrorKind;
use std::path::Path;

use crate::agent::memory::body::BodyRead;

/// 지시 파일 하나를 이름(경로)으로 골라 읽음. 없음·실패를 구분해 돌려줌.
#[must_use]
pub fn load_body(path: &Path) -> BodyRead {
    match std::fs::read_to_string(path) {
        Ok(text) => BodyRead::Present { text },
        Err(error) if error.kind() == ErrorKind::NotFound => BodyRead::Missing,
        Err(_) => BodyRead::Failed,
    }
}
