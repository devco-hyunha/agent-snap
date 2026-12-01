//! 비밀 값 래퍼. Debug에는 값을 내지 않음.

use crate::locale::config::SECRET_REDACTED;

/// 비밀 문자열. Debug에서는 가렸음 표시만.
/// 값 비교는 래퍼끼리 같을 때만.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(String);

impl SecretString {
    /// 문자열을 비밀 값으로 감쌈.
    pub const fn new(value: String) -> Self {
        Self(value)
    }

    /// 실제 값. 전송·저장이 필요한 지점에서만.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for SecretString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SecretString({SECRET_REDACTED})")
    }
}

impl<'de> serde::Deserialize<'de> for SecretString {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(Self(value))
    }
}
