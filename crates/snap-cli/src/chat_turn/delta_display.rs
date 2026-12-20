//! 델타 조각 콘솔 표시. 본문은 그대로, 생각은 구분 표시를 앞에 붙여 보여 줌.

use snap_core::agent::chat::DisplayKind;
use snap_core::agent::chat::display_lines_of;
use snap_core::agent::chat::reasoning_marked;
use snap_core::llm::ChunkDelta;

/// 델타 조각 하나를 콘솔에 보여 줌. 생각 조각은 구분 표시를 앞에 붙임(로케일 키만 씀).
pub fn print_delta(chunk: &ChunkDelta) {
    for line in display_lines_of(chunk) {
        match line.kind {
            DisplayKind::Content => print!("{}", line.text),
            DisplayKind::Reasoning => println!("{}", reasoning_marked(&line.text)),
        }
    }
}
