//! 압축 상한 묶음 타입. 판정에 쓰는 값만 담고 계산은 각각의 파일이 맡음.

/// 1단 잘라내기와 꼬리 보존에 쓰는 상한 묶음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PruneLimits {
    /// 줄일 도구가 건드리는 최소 글자 수.
    pub min_chars: usize,

    /// 잘린 자리 앞쪽 보존 글자 수.
    pub head_chars: usize,

    /// 잘린 자리 뒤쪽 보존 글자 수.
    pub tail_chars: usize,

    /// 최근 꼬리 보존 메시지 수.
    pub tail_messages: usize,
}

impl Default for PruneLimits {
    /// 기본 상한은 `consts/compact` 값으로 만듦.
    fn default() -> Self {
        Self {
            min_chars: crate::consts::compact::COMPACT_PRUNE_MIN_CHARS,
            head_chars: crate::consts::compact::COMPACT_PRUNE_HEAD_CHARS,
            tail_chars: crate::consts::compact::COMPACT_PRUNE_TAIL_CHARS,
            tail_messages: crate::consts::compact::COMPACT_TAIL_MESSAGES,
        }
    }
}
