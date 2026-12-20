//! 파인아웃 합성 감시체. 청크 감시체들을 한 자리에서 이어 붙여 첫 감지를 돌려줌.
//! 새 감시 규칙을 만드는 파일이 아니라, 여러 감시체의 호출 순서만 맡는 배선 코드.

use serde_json::Value;

use crate::llm::ChunkDelta;
use crate::monitor::Monitor;
use crate::monitor::detect::Detection;

/// 감시체 여러 개를 한 자리에 합성함. 목록 순서대로 부르고 첫 감지에서 멈춤.
pub struct CompositeMonitor {
    /// 합성한 감시체 목록. 호출 순서도 이 순서.
    monitors: Vec<Box<dyn Monitor>>,
}

impl Default for CompositeMonitor {
    /// 빈 합성체 하나를 만듦.
    fn default() -> Self {
        Self::new()
    }
}

impl CompositeMonitor {
    /// 빈 합성체 하나를 만듦. 감시체는 `push`로 순서대로 넣음.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            monitors: Vec::new(),
        }
    }

    /// 감시체 하나를 목록 끝에 합성함.
    pub fn push<M>(&mut self, monitor: M)
    where
        M: Monitor + 'static,
    {
        self.monitors.push(Box::new(monitor));
    }
}

impl Monitor for CompositeMonitor {
    /// 청크 감시: 목록 순서대로 부르고 첫 감지 결과를 반환. 감지가 없으면 없음.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        for monitor in &mut self.monitors {
            match monitor.on_chunk(chunk) {
                Detection::None => {}
                found => return found,
            }
        }
        Detection::None
    }

    /// 스텝 감시: 목록 순서대로 부르고 첫 감지 결과를 반환. 감지가 없으면 없음.
    fn on_step(&mut self, tool_name: &str, arguments: &Value) -> Detection {
        for monitor in &mut self.monitors {
            match monitor.on_step(tool_name, arguments) {
                Detection::None => {}
                found => return found,
            }
        }
        Detection::None
    }
}
