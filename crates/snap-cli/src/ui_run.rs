//! `snap ui` 실행기. 같은 폴더 또는 `PATH`에서 `snap-app`을 찾아 작업 폴더 인자와 함께 실행.

use std::env;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use snap_core::locale::run::UI_APP_NOT_FOUND;
use snap_core::locale::run::UI_LAUNCH_FAILED;

/// `snap-app` 실행 파일 이름(OS별 확장자 포함).
const APP_BIN_NAME: &str = if cfg!(windows) {
    "snap-app.exe"
} else {
    "snap-app"
};

/// 작업 폴더 인자를 정규화해 `snap-app` 실행. 성공 시 0, 실패 시 1 반환.
pub fn run_ui(workspace: Option<&str>) -> i32 {
    let target = resolve_workspace_path(workspace);
    let Some(app_bin) = find_app_binary() else {
        eprintln!("{UI_APP_NOT_FOUND}: {APP_BIN_NAME}");
        return 1;
    };
    let mut cmd = Command::new(&app_bin);
    if let Some(dir) = target {
        cmd.arg("--workspace").arg(dir);
    }
    match cmd.spawn() {
        Ok(_) => 0,
        Err(error) => {
            eprintln!("{UI_LAUNCH_FAILED}: {error}");
            1
        }
    }
}

/// 지정 경로 또는 현재 작업 폴더를 절대 경로로 정규화.
fn resolve_workspace_path(raw: Option<&str>) -> Option<PathBuf> {
    let candidate = match raw {
        Some(text) if !text.trim().is_empty() => PathBuf::from(text.trim()),
        _ => env::current_dir().ok()?,
    };
    std::fs::canonicalize(&candidate).ok().or(Some(candidate))
}

/// 현재 실행 파일 옆 폴더 우선, 없으면 `PATH`에서 `snap-app` 탐색.
fn find_app_binary() -> Option<PathBuf> {
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let sibling = dir.join(APP_BIN_NAME);
        if is_executable_file(&sibling) {
            return Some(sibling);
        }
    }
    let path_var = env::var_os("PATH")?;
    for entry in env::split_paths(&path_var) {
        let candidate = entry.join(APP_BIN_NAME);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

/// 대상 경로가 존재하는 일반 파일인지 확인.
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}
