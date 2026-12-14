//! 본문 온디맨드 로드. 색인이 가리키는 파일 하나만 필요할 때 읽음.
//! 스캔·목록 나열은 하지 않음(지시 파일 색인은 04-2 T4 범위, 여기선 메모리 본문만).

use std::io::ErrorKind;
use std::path::Path;

/// 색인이 가리킨 본문 파일 하나를 읽음. 없음·실패를 구분해 돌려줌.
#[must_use]
pub fn load_body(memory_dir: &Path, name: &str) -> BodyRead {
    let path = memory_dir.join(name);
    match std::fs::read_to_string(&path) {
        Ok(text) => BodyRead::Present { text },
        Err(error) if error.kind() == ErrorKind::NotFound => BodyRead::Missing,
        Err(_) => BodyRead::Failed,
    }
}

/// 본문 파일 읽기 결과. 세 갈래(있음·없음·실패)로 나눔.
/// 지시 파일 색인(`agent/instruction_index`)도 같은 타입을 재사용한다(한곳 정본).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyRead {
    /// 파일 있음. 원문 그대로 담음.
    Present {
        /// 본문 원문.
        text: String,
    },

    /// 파일 없음.
    Missing,

    /// 읽기 실패(권한·인코딩).
    Failed,
}
