//! 설정 읽기·저장 모듈 선언과 재수출.
//! OS별 파일은 cfg 한 줄로만 염.
pub mod checkpoint_paths;
pub mod credentials;
mod defaults;
mod error;
pub mod keys;
mod monitor_loop;
mod monitor_types;
mod paths;
pub mod reader;
pub mod save;
pub mod secret_string;
pub mod types;
pub mod validate;

pub use credentials::CredentialsError;
pub use credentials::credentials_from_str;
pub use credentials::find_api_key;
pub use credentials::read_credentials;
pub use error::ConfigError;
pub use keys::resolve_api_key;
pub use monitor_loop::correction_loop;
pub use monitor_types::types::MonitorRuleSettings;
pub use monitor_types::types::MonitorSettings;
pub use monitor_types::types::MonitorStrategySettings;
pub use paths::config_dir_from_env;
pub use paths::config_dir_from_value;
pub use paths::config_dir_in;
pub use paths::snap_file_in;
pub use reader::config_from_str;
pub use reader::read_config;
pub use secret_string::SecretString;
pub use types::AgentSettings;
pub use types::Config;
pub use types::ContextSettings;
pub use types::EndpointConfig;
pub use types::HttpSettings;
pub use types::ModelConfig;
pub use types::Sampling;
pub use types::SearchSettings;
pub use types::ServerSettings;
pub use validate::ValidationError;

#[cfg(windows)]
pub use windows::config_dir;
#[cfg(windows)]
mod windows;

#[cfg(all(unix, not(windows)))]
pub use unix::config_dir;
#[cfg(all(unix, not(windows)))]
mod unix;
