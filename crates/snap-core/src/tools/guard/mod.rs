//! 파일 도구 경로 검사 선언과 재수출.

pub(crate) mod entry;
pub(crate) mod path;
pub(crate) mod secret;

pub(crate) use entry::guarded_path;
pub(crate) use entry::guarded_root;
