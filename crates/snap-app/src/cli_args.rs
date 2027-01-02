//! 데스크톱 앱 실행 인자 파싱. `--workspace <경로>`를 추출하고 작업 폴더를 정규화.

use std::path::Path;
use std::path::PathBuf;

use snap_core::server::listener::routes::normalize_dir;

/// 작업 폴더 지정 플래그.
const WORKSPACE_FLAG: &str = "--workspace";

/// 인자 배열에서 `--workspace <경로>` 또는 `--workspace=<경로>` 값을 추출.
pub fn parse_workspace_arg(args: &[String]) -> Option<PathBuf> {
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == WORKSPACE_FLAG {
            let value = iter.next()?.trim();
            if !value.is_empty() {
                return Some(PathBuf::from(value));
            }
            return None;
        }
        if let Some(value) = arg.strip_prefix("--workspace=") {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                return Some(PathBuf::from(trimmed));
            }
        }
    }
    None
}

/// 인자 배열과 기준 작업 폴더로 최종 작업 폴더 경로를 결정.
pub fn resolve_workspace_from(args: &[String], cwd: &Path) -> PathBuf {
    let candidate = match parse_workspace_arg(args) {
        Some(path) if path.is_absolute() => path,
        Some(rel) => cwd.join(rel),
        None => cwd.to_path_buf(),
    };
    normalize_dir(&candidate)
}

/// 현재 프로세스 인자와 작업 폴더 기준으로 초기 작업 폴더를 결정.
pub fn resolve_initial_workspace() -> PathBuf {
    let args: Vec<String> = std::env::args().collect();
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    resolve_workspace_from(&args, &cwd)
}
