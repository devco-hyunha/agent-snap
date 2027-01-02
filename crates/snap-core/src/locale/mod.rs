//! 로케일 모듈. 도메인별 문구를 전역 런타임 언어(`ko`·`en`)에 따라 조회.

pub mod en;
pub mod ko;
pub mod language;
pub mod runtime;
pub mod slice;

pub use language::Language;
pub use language::current_language;
pub use language::set_language;
pub use language::set_language_code;
pub use runtime::LocaleKey;
pub use slice::LocaleSlice;

include!(concat!(env!("OUT_DIR"), "/locale_domains.rs"));
