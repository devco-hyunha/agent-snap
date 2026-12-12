//! Linux 자격 파일 모드 백업 타입.

use std::fs::Permissions;

/// 기존 자격 파일 모드 백업.
pub(crate) struct KeptAccess(pub(crate) Permissions);
