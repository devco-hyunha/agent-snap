//! Windows 기존 자격 파일 접근목록 보존. 저장 전 DACL을 되돌림.

use std::path::Path;
use std::process::Command;

use crate::config::save::error::ConfigSaveError;
use crate::consts::spawn::{
    POWERSHELL_MODULES_FOLDER, POWERSHELL_SYSTEM_MODULES_FOLDER, PROGRAM_FILES_FALLBACK,
    SYSTEM_ROOT_FALLBACK,
};

use super::detail;
use super::kept::KeptAccess;

/// 기존 자격 파일 접근목록 SDDL을 임시 파일로 저장함.
pub(crate) fn capture_existing(path: &Path) -> Result<KeptAccess, ConfigSaveError> {
    let folder = path
        .parent()
        .ok_or_else(|| ConfigSaveError::CredentialsPermission {
            path: path.display().to_string(),
            detail: "parent folder missing".to_owned(),
        })?;
    let sddl_path = folder.join(format!(
        ".{}.sddl.bak",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("credentials")
    ));
    let script = format!(
        "(Get-Acl -LiteralPath {}).Sddl | Set-Content -LiteralPath {} -Encoding ascii",
        ps_literal(path),
        ps_literal(&sddl_path)
    );
    run_powershell(&script).map_err(|detail| ConfigSaveError::CredentialsPermission {
        path: path.display().to_string(),
        detail,
    })?;
    if !sddl_path.is_file() {
        return Err(ConfigSaveError::CredentialsPermission {
            path: path.display().to_string(),
            detail: "sddl backup file missing".to_owned(),
        });
    }
    Ok(KeptAccess { sddl_path })
}

/// 저장해 둔 DACL을 자격 파일에 되돌림. 소유자·감사 목록은 건드리지 않음.
pub(crate) fn restore_existing(path: &Path, kept: KeptAccess) -> Result<(), ConfigSaveError> {
    let script = format!(
        "$sddl = (Get-Content -LiteralPath {} -Raw).Trim(); \
         $src = New-Object System.Security.AccessControl.FileSecurity; \
         $src.SetSecurityDescriptorSddlForm($sddl); \
         $dst = Get-Acl -LiteralPath {}; \
         $dst.SetAccessRuleProtection($src.AreAccessRulesProtected, $false); \
         foreach ($rule in @($dst.Access)) {{ [void]$dst.RemoveAccessRule($rule) }}; \
         foreach ($rule in $src.Access) {{ $dst.AddAccessRule($rule) }}; \
         Set-Acl -LiteralPath {} -AclObject $dst",
        ps_literal(&kept.sddl_path),
        ps_literal(path),
        ps_literal(path)
    );
    run_powershell(&script).map_err(|detail| ConfigSaveError::CredentialsPermission {
        path: path.display().to_string(),
        detail,
    })
}

/// PowerShell -LiteralPath용 작은따옴표 문자열.
fn ps_literal(path: &Path) -> String {
    let text = path.to_string_lossy();
    format!("'{}'", text.replace('\'', "''"))
}

/// PowerShell 5.1 모듈 폴더 두 곳을 세미콜론으로 붙인 경로. 부모 셸이 물려준 경로를 덮어쓴다.
fn module_paths() -> String {
    let program_files =
        std::env::var("ProgramFiles").unwrap_or_else(|_| PROGRAM_FILES_FALLBACK.to_owned());
    let system_root =
        std::env::var("SystemRoot").unwrap_or_else(|_| SYSTEM_ROOT_FALLBACK.to_owned());
    let modules = [
        format!(r"{program_files}\{POWERSHELL_MODULES_FOLDER}"),
        format!(r"{system_root}\{POWERSHELL_SYSTEM_MODULES_FOLDER}"),
    ];
    modules.join(";")
}

/// PowerShell 명령을 실행함. 종료 코드 0만 성공. 실패하면 도구 메시지를 돌려줌.
fn run_powershell(script: &str) -> Result<(), String> {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("PSModulePath", module_paths())
        .output()
        .map_err(|e| format!("powershell spawn failed: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    Err(detail::tool_detail("powershell", &output))
}
