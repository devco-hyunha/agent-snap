//! 설정 저장. 검증·엔드포인트·모델·자격 키·선택 규칙·오류 값을 파일로 나눔.
mod credentials;
mod endpoint;
mod error;
mod errors;
mod keys;
mod model;
mod pair;
mod select;
mod validated;

pub use credentials::add_key;
pub use credentials::remove_key;
pub use credentials::rename_key;
pub use credentials::update_key;
pub use endpoint::add_endpoint;
pub use endpoint::remove_endpoint;
pub use endpoint::rename_endpoint;
pub use endpoint::update_endpoint;
pub use error::ConfigSaveError;
pub use model::ModelChanges;
pub use model::add_model;
pub use model::remove_model;
pub use model::update_model;
pub use pair::replace_credentials_then_config;

#[cfg(windows)]
pub use credentials::set_force_acl_assemble_fail;
