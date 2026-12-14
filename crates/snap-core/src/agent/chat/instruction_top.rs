//! 사용자 지시 최상위 배치. 대화 중 사용자가 준 지시가 파일 지시(AGENTS.md 등)보다
//! 최상위(맥락 앞)에 놓이도록 주입 텍스트를 조립함. 04-1 T4 이관분(사용자 결정 2026-12-12).

/// 지시 블록 한 덩어리. 종류와 원문을 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionBlock {
    /// 지시 종류(사용자 직접 지시·파일 지시).
    pub kind: InstructionKind,

    /// 지시 원문.
    pub text: String,
}

/// 지시 종류. 사용자 직접 지시가 파일 지시보다 최상위.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionKind {
    /// 사용자가 대화 중 직접 준 지시(최상위).
    UserDirect,

    /// 파일에서 읽은 지시(AGENTS.md 등, 그 뒤에 옴).
    FileBased,
}

/// 지시 블록들을 최상위 배치로 정렬해 한 덩어리로 조립함.
/// 사용자 직접 지시가 파일 지시보다 앞에 오도록 함. 빈 원문은 건너뜀.
#[must_use]
pub fn assemble_top_first(blocks: &[InstructionBlock]) -> String {
    let mut ordered: Vec<&InstructionBlock> = blocks.iter().collect();
    // 사용자 직접 지시가 먼저 오도록 정렬(안정 정렬: 같은 종류는 원 순서 유지).
    ordered.sort_by_key(|block| match block.kind {
        InstructionKind::UserDirect => 0,
        InstructionKind::FileBased => 1,
    });
    let mut texts = Vec::new();
    for block in ordered {
        let trimmed = block.text.trim();
        if !trimmed.is_empty() {
            texts.push(trimmed.to_owned());
        }
    }
    texts.join("\n\n")
}
