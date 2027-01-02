//! 글자 반복 감시 모듈. 감시체·타입·정규화·스캔을 파일로 나눔.

mod char_scan;
mod cusum;
mod monitor;
mod normalize;
mod punct_scan;
mod types;
mod window;

pub use cusum::CusumRepetitionDetector;
pub use cusum::ReasoningBudgetGuard;
pub use monitor::RepetitionMonitor;
pub use types::RepetitionCandidate;
