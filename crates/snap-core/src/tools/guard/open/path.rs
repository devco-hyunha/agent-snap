//! 보호 경로의 열기 로직. 타입 정의는 `types.rs`에 둠.

use std::fs::File;
use std::fs::OpenOptions;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

#[cfg(all(unix, not(windows)))]
use super::unix::link_free_options;
#[cfg(all(unix, not(windows)))]
use super::unix::opened_is_reparse_point;

#[cfg(windows)]
use super::windows::link_free_options;
#[cfg(windows)]
use super::windows::opened_is_reparse_point;

use super::link::below_working_dir;
use super::link::escapes_symlink;
use super::link::resolve_root;
use super::types::OpenDenied;
use super::types::OpenPath;
use super::verify::verify_opened_location;

impl OpenPath {
    /// 이미 경계 검사를 통과한 경로로 열기 대상을 확정.
    #[must_use]
    pub fn from_guarded(working_dir: &Path, target: PathBuf) -> Self {
        Self {
            root: resolve_root(working_dir),
            target,
        }
    }

    /// 링크를 따라가지 않고 열어 본문을 읽음.
    pub fn read_text(&self) -> Result<String, OpenDenied> {
        let mut opened = self.open(|options| {
            options.read(true);
        })?;
        let mut text = String::new();
        opened.read_to_string(&mut text).map_err(|_| OpenDenied)?;
        Ok(text)
    }

    /// 링크를 따라가지 않고 열어 본문을 씀.
    pub fn write_text(&self, content: &str) -> Result<(), OpenDenied> {
        let mut opened = self.open(|options| {
            options.write(true).create(true).truncate(true);
        })?;
        opened.write_all(content.as_bytes()).map_err(|_| OpenDenied)
    }

    /// 배타 생성. 기존 일반 파일·연결 자리는 거부.
    pub fn create_exclusive(&self) -> Result<File, OpenDenied> {
        self.open(|options| {
            options.write(true).create_new(true);
        })
    }

    /// 열기 옵션에 링크 거부를 붙이고 열고, 부모·연 뒤 자리를 확인.
    fn open(&self, configure: impl FnOnce(&mut OpenOptions)) -> Result<File, OpenDenied> {
        let mut options = OpenOptions::new();
        configure(&mut options);
        link_free_options(&mut options);
        if self.parent_is_escaping() {
            return Err(OpenDenied);
        }
        let opened = options.open(&self.target).map_err(|_| OpenDenied)?;
        if opened_is_reparse_point(&opened) {
            return Err(OpenDenied);
        }
        verify_opened_location(&opened, &self.target)?;
        Ok(opened)
    }

    /// 부모와 그 조상이 링크로 작업 폴더 밖을 가리키는지 확인.
    fn parent_is_escaping(&self) -> bool {
        let parent = self.target.parent().unwrap_or(&self.target);
        parent
            .ancestors()
            .take_while(|ancestor| *ancestor == parent || below_working_dir(ancestor, &self.root))
            .any(|ancestor| escapes_symlink(&self.root, ancestor))
    }
}
