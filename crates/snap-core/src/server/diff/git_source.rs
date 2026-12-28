//! git 소스. 워킹 트리 변경 목록과 이전·이후 파일 내용을 git에서 읽는다.

use std::path::Path;
use std::process::Command;

/// 워킹 트리에서 바뀐 파일 경로 목록.
pub fn changed_paths(project_dir: &Path) -> Vec<String> {
    let output = Command::new("git")
        .args(["diff", "HEAD", "--name-only"])
        .current_dir(project_dir)
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// HEAD 시점의 파일 내용. HEAD에 없던 파일이면 빈 내용.
pub fn head_content(project_dir: &Path, path: &str) -> String {
    let output = Command::new("git")
        .args(["show", &format!("HEAD:{path}")])
        .current_dir(project_dir)
        .output();
    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        _ => String::new(),
    }
}

/// 워킹 트리의 파일 내용. 삭제된 파일이면 빈 내용.
pub fn working_content(project_dir: &Path, path: &str) -> String {
    std::fs::read_to_string(project_dir.join(path)).unwrap_or_default()
}
