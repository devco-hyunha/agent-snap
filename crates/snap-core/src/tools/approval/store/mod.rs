//! 승인 규칙 저장 모듈 선언과 재수출.
//! 저장은 패턴 단위만 받고, 비밀 조각 검사 후 사용자 설정 폴더 파일에 씀(결정 30).
mod error;
mod load;
mod save;
mod serialize;

pub use error::RuleStoreError;
pub use load::load_rules;
pub use save::save_rules;
