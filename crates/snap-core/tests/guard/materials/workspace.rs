//! 작업 폴더 아래 심볼릭 링크를 여는 `Workspace` 재료 창구.
//! 링크 만들기는 OS별 파일(`windows.rs`·`unix.rs`)의 정본을 재사용만 함.

use std::path::Path;
use std::path::PathBuf;

use crate::shared::Workspace;
use crate::shared::create_parent;

use super::make_symlink;
use super::make_symlink_dir;

impl Workspace {
    /// 작업 폴더 아래에 파일 심볼릭 링크를 만듦. OS 권한이 없으면 없음.
    pub fn link_in_working(&self, name: &str, target: &Path) -> Option<PathBuf> {
        let link = self.dir().join(name);
        create_parent(&link);
        make_symlink(target, &link)
    }

    /// 작업 폴더 아래에 폴더 심볼릭 링크를 만듦. OS 권한이 없으면 없음.
    pub fn link_dir_in_working(&self, name: &str, target: &Path) -> Option<PathBuf> {
        let link = self.dir().join(name);
        create_parent(&link);
        make_symlink_dir(target, &link)
    }
}
