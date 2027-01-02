//! CUSUM 누적 반복 감지기와 사고(reasoning) 토큰 예산 상한 감지기(05 논문군 보완).

/// CUSUM 누적 반복 감지기.
/// 반복 유사도 점수 `score`가 `drift`를 넘을수록 누적합이 증가해 `threshold` 도달 시 감지.
#[derive(Debug, Clone)]
pub struct CusumRepetitionDetector {
    /// 허용 기준 편차(드리프트).
    drift: f64,
    /// 경보 임계치.
    threshold: f64,
    /// 현재 누적합.
    cumulative: f64,
}

impl CusumRepetitionDetector {
    /// 드리프트와 임계치로 감지기 생성.
    #[must_use]
    pub const fn new(drift: f64, threshold: f64) -> Self {
        Self {
            drift,
            threshold,
            cumulative: 0.0,
        }
    }

    /// 새 반복 점수(0.0~1.0)를 반영하고 임계치 초과 여부를 반환.
    pub fn push_score(&mut self, score: f64) -> bool {
        self.cumulative = (self.cumulative + score - self.drift).max(0.0);
        self.cumulative >= self.threshold
    }

    /// 누적 상태 초기화.
    pub fn reset(&mut self) {
        self.cumulative = 0.0;
    }
}

/// 사고(reasoning) 문자 예산 상한 감지기.
#[derive(Debug, Clone)]
pub struct ReasoningBudgetGuard {
    /// 허용 최대 추론 문자 수.
    max_chars: usize,
    /// 누적 추론 문자 수.
    seen_chars: usize,
}

impl ReasoningBudgetGuard {
    /// 상한 문자 수로 감지기 생성.
    #[must_use]
    pub const fn new(max_chars: usize) -> Self {
        Self {
            max_chars,
            seen_chars: 0,
        }
    }

    /// 새 추론 조각 길이를 누적하고 상한 초과 여부를 반환.
    pub fn record(&mut self, text: &str) -> bool {
        self.seen_chars = self.seen_chars.saturating_add(text.chars().count());
        self.seen_chars > self.max_chars
    }
}
