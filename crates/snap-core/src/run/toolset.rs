//! 턴 도구 등록 목록 조립 정본. 단발 실행(`once`)과 대화형 루프 연결부가 함께 부름.

use crate::tools::EditFile;
use crate::tools::GlobPaths;
use crate::tools::GrepText;
use crate::tools::ListDir;
use crate::tools::ReadFile;
use crate::tools::RunCommand;
use crate::tools::ToolRegistry;
use crate::tools::WriteFile;

/// 실행에 등록할 도구 목록. 읽기 4종 + 쓰기 2종 + 명령 1종.
#[must_use]
pub fn build_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let _ = registry.register(Box::new(ReadFile));
    let _ = registry.register(Box::new(GrepText));
    let _ = registry.register(Box::new(GlobPaths));
    let _ = registry.register(Box::new(ListDir));
    let _ = registry.register(Box::new(WriteFile));
    let _ = registry.register(Box::new(EditFile));
    let _ = registry.register(Box::new(RunCommand));
    registry
}
