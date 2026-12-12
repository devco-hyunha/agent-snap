//! 점검 경로 시험 판 조립 재료. 임시 폴더·목록·고정 시계를 한 판으로 모음.

use std::path::PathBuf;

use snap_core::config::Config;
use snap_core::tools::ToolContext;
use snap_core::tools::background::BackgroundList;

use crate::materials::FixedClock;
use crate::materials::START;
use crate::materials_approver::AllowAll;

/// 점검 경로 전용 작업 폴더와 목록·고정 시계를 갖춘 임시 판.
pub struct CheckWorkspace {
    /// 점검 세션의 작업 기준 폴더. 임시 폴더를 들고 있는 값.
    _temp: tempfile::TempDir,

    /// 점검용 설정 폴더.
    config_dir: PathBuf,

    /// 점검 대상이 모이는 백그라운드 목록.
    background: BackgroundList,

    /// 점검 시각 계정에 쓸 고정 시계. 시험은 이 시계로 전·후를 맞춤.
    clock: FixedClock,
}

impl CheckWorkspace {
    /// 빈 임시 작업 폴더와 점검용 목록·고정 시계를 갖춘 재료를 만듦.
    #[allow(clippy::expect_used)]
    pub fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let dir = temp.path().to_path_buf();
        Self {
            _temp: temp,
            config_dir: dir,
            background: BackgroundList::new(),
            clock: FixedClock::new(START),
        }
    }

    /// 점검 세션의 작업 기준 폴더 경로.
    pub fn dir(&self) -> &std::path::Path {
        self._temp.path()
    }

    /// 점검 대상 목록 참조.
    pub fn background(&self) -> &BackgroundList {
        &self.background
    }

    /// 점검 시각 계정에 쓸 고정 시계 참조.
    pub fn clock(&self) -> &FixedClock {
        &self.clock
    }

    /// 점검 경로 컨텍스트. 작업 폴더·목록·시계를 함께 주입.
    pub fn context<'a>(&'a self, config: &'a Config) -> ToolContext<'a> {
        ToolContext::with_clock(
            self.dir(),
            self.config_dir.as_path(),
            config,
            &AllowAll,
            tokio_util::sync::CancellationToken::new(),
            self.background(),
            self.clock(),
        )
    }
}
