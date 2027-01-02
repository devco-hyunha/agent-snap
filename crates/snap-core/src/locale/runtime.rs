//! 한국어·영어 원문을 함께 보유하고 조회 시점의 활성 언어 문구를 반환하는 로케일 키.

use std::fmt;
use std::ops::Deref;

use serde::Serialize;
use serde::Serializer;

use crate::locale::language::Language;
use crate::locale::language::current_language;

/// 조회 시점의 활성 언어에 맞는 정적 문자열을 반환하는 로케일 키.
#[derive(Debug)]
pub struct LocaleKey {
    ko: &'static str,
    en: &'static str,
}

impl LocaleKey {
    /// 한국어·영어 정적 문자열 쌍으로 로케일 키를 생성.
    #[must_use]
    pub const fn new(ko: &'static str, en: &'static str) -> Self {
        Self { ko, en }
    }

    /// 현재 활성 언어에 해당하는 정적 문자열을 반환.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match current_language() {
            Language::Ko => self.ko,
            Language::En => self.en,
        }
    }

    /// 현재 활성 언어 문구를 소유 문자열로 복제.
    #[must_use]
    pub fn to_owned(&self) -> String {
        self.as_str().to_owned()
    }
}

impl Deref for LocaleKey {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl AsRef<str> for LocaleKey {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Serialize for LocaleKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl fmt::Display for LocaleKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<LocaleKey> for String {
    fn from(key: LocaleKey) -> Self {
        key.as_str().to_owned()
    }
}

macro_rules! impl_eq_str {
    ($($ty:ty),+ $(,)?) => {$(
        impl PartialEq<$ty> for LocaleKey {
            fn eq(&self, other: &$ty) -> bool {
                self.as_str() == AsRef::<str>::as_ref(other)
            }
        }
        impl PartialEq<LocaleKey> for $ty {
            fn eq(&self, other: &LocaleKey) -> bool {
                AsRef::<str>::as_ref(self) == other.as_str()
            }
        }
    )+};
}

impl_eq_str!(str, &str, String, &String);
