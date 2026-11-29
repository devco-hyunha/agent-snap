//! 도구 등록 목록 자리. 등록과 이름 조회의 한곳 정본.

use crate::tools::registry::error::RegistryError;
use crate::tools::tool::Tool;

/// 등록한 도구를 이름으로 찾는 한곳 정본. 목록 밖에서 이름을 찾지 않음.
///
/// 등록은 도구 구현 하나당 파일 하나 규칙을 따르는 객체만 받음.
pub struct ToolRegistry {
    /// 등록한 도구. 등록 순서를 그대로 유지함.
    tools: Vec<Box<dyn Tool>>,
}

impl ToolRegistry {
    /// 빈 등록 목록.
    pub const fn new() -> Self {
        Self { tools: Vec::new() }
    }

    /// 도구 하나를 등록함. 같은 이름이 이미 있으면 등록하지 않고 거부 오류를 돌려줌.
    pub fn register(&mut self, tool: Box<dyn Tool>) -> Result<(), RegistryError> {
        if self.find(tool.name()).is_some() {
            return Err(RegistryError::DuplicateName {
                name: tool.name().to_owned(),
            });
        }
        self.tools.push(tool);
        Ok(())
    }

    /// 이름으로 도구 하나를 찾음. 목록에 없으면 없음.
    pub fn find(&self, name: &str) -> Option<&dyn Tool> {
        self.tools
            .iter()
            .find(|tool| tool.name() == name)
            .map(Box::as_ref)
    }

    /// 등록한 도구 목록. 등록 순서대로 읽기.
    pub fn tools(&self) -> &[Box<dyn Tool>] {
        &self.tools
    }

    /// 등록한 도구 수.
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    /// 등록한 도구가 하나도 없는지.
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
