//! 메모리 계층 모듈 선언과 재수출.
//! 경로 해석은 `paths`, 색인 상한 판정은 `limits`, 나이 표기는 `age`,
//! 매번 로드는 `index`, 상시 층은 `standing`, 본문 온디맨드는 `body`가 맡음.

pub mod age;
pub mod body;
pub mod index;
pub mod limits;
pub mod paths;
pub mod standing;

pub use age::age_mark;
pub use index::IndexLoad;
pub use index::load_index;
pub use limits::IndexLimit;
pub use limits::apply_limit;
pub use paths::memory_dir_in;
pub use paths::standing_file_in;
pub use standing::standing_line;
