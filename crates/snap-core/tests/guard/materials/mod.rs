//! 경로 경계·차단 시험 재료. 공용 재료 위에 심볼릭 링크 창구만 얹음.
//! 심볼릭 링크 만들기는 OS별 파일(`windows.rs`·`unix.rs`)에만 둠.

use std::path::Path;
use std::path::PathBuf;

use crate::shared::create_parent;

pub use crate::approver::approver;
pub use crate::shared::Workspace;
pub use crate::shared::config;
pub use crate::shared::context_of;

#[cfg(all(unix, not(windows)))]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(all(unix, not(windows)))]
pub use unix::make_symlink;
#[cfg(windows)]
pub use windows::make_symlink;

impl Workspace {
    /// 작업 폴더 아래에 심볼릭 링크를 만듦. OS 권한이 없으면 없음.
    pub fn link_in_working(&self, name: &str, target: &Path) -> Option<PathBuf> {
        let link = self.dir().join(name);
        create_parent(&link);
        make_symlink(target, &link)
    }
}
