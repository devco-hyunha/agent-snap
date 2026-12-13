//! 2단계 색인 조립. 스캔 행을 경유한 색인 텍스트로 조립해 모델 요청 앞에 주입한다.
//! 나이 표기는 메모리 계층(`agent/memory/age`) 관례를 재사용하고,
//! 상한을 넘는분은 싣지 않고 표시만 남김(메모리 색인 상한 관행).

use crate::agent::instruction_index::types::IndexEntry;
use crate::agent::memory::age::indexed_line_with_age;
use crate::consts::instruction_index::scan::SCAN_MAX_ENTRIES;
use crate::locale::instruction_index::INDEX_OVER_LIMIT;
use crate::locale::instruction_index::INDEX_ROW_MARK;

/// 조립 결과. 주입할 색인 텍스트와 초과 표시를 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexAssemble {
    /// 주입할 색인 텍스트(행마다 한 줄). 스캔 결과가 비면 빈 문자열.
    pub text: String,

    /// 상한을 넘긴 행 수. 넘기지 않았으면 0.
    pub over_by: usize,
}

impl IndexAssemble {
    /// 상한 초과 표시 문구. 초과의 행이 없으면 없음.
    #[must_use]
    pub fn over_limit_notice(&self) -> Option<String> {
        (self.over_by > 0).then(|| INDEX_OVER_LIMIT.replace("{}", &self.over_by.to_string()))
    }
}

/// 스캔 행 목록을 색인 텍스트로 조립. 상한(`SCAN_MAX_ENTRIES`)을 넘는분은 싣지 않음.
/// 나이 표기는 `now_seconds`와 각 행의 수정 시각(초)으로 붙임.
#[must_use]
pub fn assemble_index(entries: &[IndexEntry], now_seconds: u64) -> IndexAssemble {
    let mut lines = Vec::new();
    let mut over_by = 0;
    for (position, entry) in entries.iter().enumerate() {
        if position >= SCAN_MAX_ENTRIES {
            over_by += 1;
            continue;
        }
        let path = entry.path.to_string_lossy();
        let modified_seconds = entry
            .modified
            .duration_since(std::time::UNIX_EPOCH)
            .map(|span| span.as_secs())
            .unwrap_or(0);
        lines.push(indexed_line_with_age(
            &INDEX_ROW_MARK.replace("{}", &path),
            now_seconds,
            modified_seconds,
        ));
    }
    IndexAssemble {
        text: lines.join("\n"),
        over_by,
    }
}
