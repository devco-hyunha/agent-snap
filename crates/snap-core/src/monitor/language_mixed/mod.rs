//! 언어 혼합 감시 모듈. 감시체·타입·스캔·제외 표식 처리를 파일로 나눈다.

mod marks;
mod monitor;
mod scan;
mod types;

pub use monitor::LanguageMixedMonitor;
pub use scan::scan_mixed_spans;
pub use types::MixedSpan;
