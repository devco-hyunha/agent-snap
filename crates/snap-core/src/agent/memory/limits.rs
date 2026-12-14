//! 색인 상한 판정. 원문 바이트와 상한만 보고 넘침 여부를 가림.
//! 초과분 처리 규칙(버림·표시)은 `index`가 맡고 이 파일은 판정만.

use crate::consts::memory::MEMORY_INDEX_MAX_BYTES;

/// 색인 상한 판정 결과.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexLimit {
    /// 상한 이내. 원문 전체를 씀.
    WithinLimit,
    /// 상한 초과. 넘은 바이트 수를 담음.
    OverLimit {
        /// 상한을 넘은 바이트 수.
        over_by: usize,
    },
}

/// 원문 바이트 수로 상한을 판정. 상한 값은 `consts/memory` 정본.
#[must_use]
pub const fn apply_limit(bytes: usize) -> IndexLimit {
    let over = bytes.saturating_sub(MEMORY_INDEX_MAX_BYTES);
    match over {
        0 => IndexLimit::WithinLimit,
        _ => IndexLimit::OverLimit { over_by: over },
    }
}
