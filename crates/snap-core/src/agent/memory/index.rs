//! 색인 매번 로드. 색인 파일을 읽고 상한을 판정해 매번 올릴 내용을 정함.
//! 초과분은 싣지 않고 표시만 달음(버림 규칙은 결정 73이 인정한 공식 관행).

use std::io::ErrorKind;
use std::path::Path;

use crate::agent::memory::limits::IndexLimit;
use crate::agent::memory::limits::apply_limit;
use crate::agent::memory::paths::index_file_in;
use crate::consts::memory::MEMORY_INDEX_MAX_BYTES;
use crate::locale::memory::MEMORY_OVER_LIMIT;

/// 색인 파일 읽기 결과. 세 갈래(있음·없음·실패)로 나눔(지시 계층 `LayerRead` 관례).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexLoad {
    /// 색인 파일 있음. 상한 판정 결과와 함께 담음.
    Present {
        /// 상한 이내이면 원문 전체, 초과면 상한까지의 앞부분.
        text: String,
        /// 상한 판정 결과.
        limit: IndexLimit,
    },

    /// 색인 파일 없음.
    Missing,

    /// 읽기 실패(권한·인코딩). 마지막 정상본을 보존하는 쪽은 부르는 쪽 책임.
    Failed,
}

impl IndexLoad {
    /// 상한 초과 표시 문구. 초과가 아니면 없음. 숫자는 locale 키 `{}` 슬롯에 채움.
    #[must_use]
    pub fn over_limit_notice(&self) -> Option<String> {
        match self {
            Self::Present {
                limit: IndexLimit::OverLimit { over_by },
                ..
            } => Some(MEMORY_OVER_LIMIT.replace("{}", &over_by.to_string())),
            _ => None,
        }
    }
}

/// 색인 파일을 매번 읽을 때 쓰는 창구. 상한을 넘는분은 버리고 표시만 남김.
/// 상한 자르기는 글자 경계에서만 함(글자 중간의 바이트 잘림은 버림).
#[must_use]
pub fn load_index(memory_dir: &Path) -> IndexLoad {
    let path = index_file_in(memory_dir);
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let limit = apply_limit(text.len());
            let text = match limit {
                IndexLimit::WithinLimit => text,
                IndexLimit::OverLimit { .. } => truncate_at_limit(&text),
            };
            IndexLoad::Present { text, limit }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => IndexLoad::Missing,
        Err(_) => IndexLoad::Failed,
    }
}

/// 상한 바이트까지의 앞부분. 상한 지점이 글자 중간이면 그 앞 글자 경계까지만 잘라 담음.
fn truncate_at_limit(text: &str) -> String {
    let mut end = MEMORY_INDEX_MAX_BYTES;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}
