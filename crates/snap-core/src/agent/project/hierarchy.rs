//! 계층 읽기 결과 타입. 작업 폴더에서 조상 방향으로 쌓인 층 목록을 담음.

/// 한 폴더의 AGENTS.md 읽기 결과. 계층 합본에 층 한 항목으로 담김.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerRead {
    /// 원문 있음. 빈 원문도 이 결과에 담음.
    Present {
        /// AGENTS.md 원문.
        text: String,
    },

    /// 파일 없음.
    Missing,

    /// 읽기 실패(권한·인코딩).
    Failed,
}

/// 조상 방향 계층 전체 읽기 결과. 한 층마다 한 항목.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayeredRules {
    /// 작업 폴더에서 조상 방향으로 쌓인 읽기 결과 목록.
    layers: Vec<LayerRead>,
}

impl LayeredRules {
    /// 층 목록으로 계층 합본을 만듦.
    #[must_use]
    pub const fn new(layers: Vec<LayerRead>) -> Self {
        Self { layers }
    }

    /// 작업 폴더에서 조상 방향으로 쌓인 읽기 결과 목록.
    #[must_use]
    pub fn layers(&self) -> &[LayerRead] {
        &self.layers
    }

    /// 원문 있음 층 수.
    #[must_use]
    pub fn present_count(&self) -> usize {
        self.layers
            .iter()
            .filter(|layer| matches!(layer, LayerRead::Present { .. }))
            .count()
    }

    /// 파일 없음 층 수.
    #[must_use]
    pub fn missing_count(&self) -> usize {
        self.layers
            .iter()
            .filter(|layer| matches!(layer, LayerRead::Missing))
            .count()
    }

    /// 읽기 실패 층 수.
    #[must_use]
    pub fn failed_count(&self) -> usize {
        self.layers
            .iter()
            .filter(|layer| matches!(layer, LayerRead::Failed))
            .count()
    }
}
