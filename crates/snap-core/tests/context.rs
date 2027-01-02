//! 컨텍스트 저널·상태 블록·회수 통합 테스트 진입점.

#[path = "context/caching_cost.rs"]
mod caching_cost;
#[path = "context/compact_sjc.rs"]
mod compact_sjc;
#[path = "context/context_inject.rs"]
mod context_inject;
#[path = "context/journal.rs"]
mod journal;
#[path = "context/memory_tools.rs"]
mod memory_tools;
#[path = "context/recall.rs"]
mod recall;
#[path = "context/state_block.rs"]
mod state_block;
#[path = "context/state_index.rs"]
mod state_index;
