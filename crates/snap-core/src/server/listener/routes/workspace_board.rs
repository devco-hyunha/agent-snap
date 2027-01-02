//! 워크스페이스 동적 허용 목록과 세션별 작업 폴더 고정 보드.

use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::RwLock;

use crate::server::listener::routes::workspace_path::normalize_dir;
use crate::server::listener::routes::workspace_path::same_path;

/// 허용 워크스페이스 목록·현재 활성 경로·세션별 고정 경로를 보관.
pub struct WorkspaceBoard {
    initial: PathBuf,
    current: RwLock<PathBuf>,
    allowed: RwLock<Vec<PathBuf>>,
    session_roots: RwLock<HashMap<String, PathBuf>>,
}

impl WorkspaceBoard {
    /// 초기 작업 폴더 하나로 보드를 생성.
    pub fn new(initial: &Path) -> Self {
        let root = normalize_dir(initial);
        Self {
            initial: root.clone(),
            current: RwLock::new(root.clone()),
            allowed: RwLock::new(vec![root]),
            session_roots: RwLock::new(HashMap::new()),
        }
    }

    /// 현재 활성 작업 폴더를 반환.
    pub fn current(&self) -> PathBuf {
        self.current
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| self.initial.clone())
    }

    /// 허용된 전체 워크스페이스 목록을 반환.
    pub fn allowed(&self) -> Vec<PathBuf> {
        self.allowed
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| vec![self.initial.clone()])
    }

    /// 존재하는 디렉터리를 정규화해 허용 목록에 추가.
    pub fn register(&self, path: &Path) -> Option<PathBuf> {
        if !path.is_dir() {
            return None;
        }
        let normalized = normalize_dir(path);
        if let Ok(mut list) = self.allowed.write()
            && !list.iter().any(|item| same_path(item, &normalized))
        {
            list.push(normalized.clone());
        }
        Some(normalized)
    }

    /// 허용 목록 안 경로로 현재 활성 워크스페이스를 전환.
    pub fn switch(&self, path: &Path) -> Option<PathBuf> {
        let normalized = normalize_dir(path);
        let matched = self
            .allowed
            .read()
            .ok()?
            .iter()
            .find(|item| same_path(item, &normalized))
            .cloned()?;
        if let Ok(mut cur) = self.current.write() {
            *cur = matched.clone();
        }
        Some(matched)
    }

    /// 특정 세션에 작업 폴더를 고정(최초 등록만 반영).
    pub fn bind_session(&self, session_id: &str, root: PathBuf) {
        if let Ok(mut map) = self.session_roots.write() {
            map.entry(session_id.to_owned()).or_insert(root);
        }
    }

    /// 세션에 고정된 작업 폴더를 조회. 미등록이면 현재 활성 워크스페이스 반환.
    pub fn project_for_session(&self, session_id: &str) -> PathBuf {
        if let Ok(map) = self.session_roots.read()
            && let Some(found) = map.get(session_id)
        {
            return found.clone();
        }
        self.current()
    }
}
