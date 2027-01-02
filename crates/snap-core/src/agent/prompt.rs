//! 시스템 프롬프트 조립·예산·외부 로더·세션 동결 모듈 선언과 재수출.

mod assemble;
mod budget;
mod freeze;
mod loader;
mod types;

pub use assemble::build_runtime_norms;
pub use assemble::system_text;
pub use assemble::system_text_with_direct;
pub use budget::truncate_utf8_bytes;
pub use freeze::PromptFreezeBoard;
pub use loader::load_external_prompt_files;
pub use types::ExternalPromptFiles;
pub use types::RuntimePromptInput;
