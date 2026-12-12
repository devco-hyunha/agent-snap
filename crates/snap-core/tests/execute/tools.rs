//! `execute` 시험 등록 목록 재료. 허용 4종과 쓰기 도구 하나를 등록한 목록을 만듦.

use snap_core::tools::GlobPaths;
use snap_core::tools::GrepText;
use snap_core::tools::ListDir;
use snap_core::tools::ReadFile;
use snap_core::tools::ToolRegistry;
use snap_core::tools::WriteFile;

/// 1차 허용 4종만 등록한 읽기 전용 등록 목록.
#[allow(clippy::expect_used)]
pub fn read_only_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry
        .register(Box::new(ReadFile))
        .expect("test registers read_file");
    registry
        .register(Box::new(GrepText))
        .expect("test registers grep");
    registry
        .register(Box::new(GlobPaths))
        .expect("test registers glob");
    registry
        .register(Box::new(ListDir))
        .expect("test registers list_dir");
    registry
}

/// 허용 4종에 쓰기 도구 하나를 더 얹은 등록 목록. 허용 밖 거부를 보는 시험이 씀.
#[allow(clippy::expect_used)]
pub fn registry_with_writer() -> ToolRegistry {
    let mut registry = read_only_registry();
    registry
        .register(Box::new(WriteFile))
        .expect("test registers write_file");
    registry
}
