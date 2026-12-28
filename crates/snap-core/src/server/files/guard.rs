//! 파일 경로 가드. 프로젝트 폴더 안의 상대 경로 요청만 통과시킴.
//! 상위 디렉터리(`..`), 절대 경로, 드라이브 접두 경로를 모두 거부함.

use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

/// 프로젝트 폴더 아래 상대 경로를 실제 경로로 바꿈. 이탈 시도는 없음.
pub fn resolve_project_path(project_dir: &Path, rel_path: &str) -> Option<PathBuf> {
    let relative = Path::new(rel_path);
    if relative.is_absolute() {
        return None;
    }
    if relative.components().any(|part| {
        matches!(
            part,
            Component::ParentDir | Component::Prefix(_) | Component::RootDir
        )
    }) {
        return None;
    }
    let joined = project_dir.join(relative);
    // 대상이 존재하면 심볼릭 링크 뒤 실제 경로가 프로젝트 폴더 안에 남는지 다시 확인.
    if let Ok(real) = joined.canonicalize() {
        let base = project_dir.canonicalize().ok()?;
        if !real.starts_with(&base) {
            return None;
        }
    }
    Some(joined)
}
