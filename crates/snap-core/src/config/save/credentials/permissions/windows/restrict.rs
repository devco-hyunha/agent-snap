//! Windows 새 자격 파일 접근목록. 소유자만 쓰게 좁힘.

use std::cell::Cell;
use std::path::Path;
use std::process::Command;

use crate::config::save::error::ConfigSaveError;

use super::detail;

thread_local! {
    /// 시험이 접근목록 조립 실패를 켜는 스위치. 스레드마다 기본은 끔.
    static FORCE_ACL_ASSEMBLE_FAIL: Cell<bool> = const { Cell::new(false) };
}

/// 시험용 접근목록 조립 실패 스위치를 바꿈.
pub fn set_force_acl_assemble_fail(value: bool) {
    FORCE_ACL_ASSEMBLE_FAIL.with(|flag| flag.set(value));
}

/// 새 자격 파일 접근목록을 소유자만으로 좁힘.
pub(crate) fn restrict_new_credentials(path: &Path) -> Result<(), ConfigSaveError> {
    if FORCE_ACL_ASSEMBLE_FAIL.with(Cell::get) {
        return Err(ConfigSaveError::CredentialsAclAssemble {
            path: path.display().to_string(),
        });
    }
    let sid = current_user_sid().map_err(|_| ConfigSaveError::CredentialsAclAssemble {
        path: path.display().to_string(),
    })?;
    let grant = owner_grant(&sid).map_err(|_| ConfigSaveError::CredentialsAclAssemble {
        path: path.display().to_string(),
    })?;
    apply_owner_acl(path, &grant).map_err(|detail| ConfigSaveError::CredentialsPermission {
        path: path.display().to_string(),
        detail,
    })
}

/// 현재 사용자 SID. 형식이 아니면 조립 실패.
fn current_user_sid() -> Result<String, ()> {
    let output = Command::new("whoami")
        .args(["/user", "/fo", "csv", "/nh"])
        .output()
        .map_err(|_| ())?;
    if !output.status.success() {
        return Err(());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let sid = text
        .split(',')
        .next_back()
        .map(str::trim)
        .map(|value| value.trim_matches('"'))
        .filter(|value| is_sid(value))
        .ok_or(())?;
    Ok(sid.to_owned())
}

/// SID로 `icacls` 부여 문자열을 만듦.
fn owner_grant(sid: &str) -> Result<String, ()> {
    if !is_sid(sid) {
        return Err(());
    }
    Ok(format!("*{sid}:(F)"))
}

/// SID 형식인지 확인.
fn is_sid(value: &str) -> bool {
    value.starts_with("S-1-") && value.len() > 4
}

/// 상속을 끊고 소유자만 쓰게 적용. 실패하면 도구 메시지를 돌려줌.
fn apply_owner_acl(path: &Path, grant: &str) -> Result<(), String> {
    let path_text = path.to_string_lossy();
    let output = Command::new("icacls")
        .args([
            path_text.as_ref(),
            "/inheritance:r",
            "/grant:r",
            grant,
            "/Q",
        ])
        .output()
        .map_err(|e| format!("icacls spawn failed: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    Err(detail::tool_detail("icacls", &output))
}
