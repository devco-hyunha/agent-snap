//! 메모리 계층 모듈 선언과 재수출.
//! 경로 해석·상한 판정·나이 표기·매번 로드·상시 층·본문 온디맨드는 각 파일이 맡음.

pub mod age;
pub mod body;
pub mod index;
pub mod limits;
pub mod paths;
pub mod standing;
pub mod write_helpers;

pub use age::age_mark;
pub use index::IndexLoad;
pub use index::load_index;
pub use limits::IndexLimit;
pub use limits::apply_limit;
pub use paths::memory_dir_for_project;
pub use paths::standing_file_in;
pub use standing::standing_line;
