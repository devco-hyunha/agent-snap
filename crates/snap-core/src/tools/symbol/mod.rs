//! 심볼 도구 도메인 선언. 도구 7종과 파서·폴백·LSP 연동을 책임별 파일로 나눔.

pub(crate) mod lsp;
pub(crate) mod parser;
pub(crate) mod results;
pub(crate) mod search;
pub mod types;

pub mod file_diagnostics;
pub mod file_symbols;
pub mod find_declaration;
pub mod find_refs;
pub mod find_symbol;
pub mod rename_symbol;
pub use lsp::client::shutdown_all_lsp_sessions;
pub mod replace_symbol;
