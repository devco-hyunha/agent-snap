//! 감시 배선 시험 재료. 델타 조각 만들기, 늦은 감시체, 모으는 감시체, 감지 모으는 감시체,
//! 프로덕션 델타 훅과 같은 배선 훅과 그 배선 조립 손.

use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::CompositeMonitor;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorWire;

/// 감시 켬·꺼짐 표시 지연 비교의 여유 한도. 조각당 늦음이 밀리초 단위로 쌓이면 한계를 넘음.
/// 지연 비교 시험 두 파일이 같은 값을 씀.
pub(crate) const DELAY_LIMIT: Duration = Duration::from_millis(100);

/// 표시 지연 비교에 쓰는 델타 조각 수. 조각당 늦음이 한도를 넘기지 않는지 재는 기준 개수.
pub(crate) const CHUNK_COUNT: usize = 24;

/// 모은 델타 본문 목록 잠금 손.
pub(crate) type SeenTexts = Arc<Mutex<Vec<String>>>;

/// 모은 감지 결과 목록 잠금 손.
pub(crate) type SeenDetections = Arc<Mutex<Vec<Detection>>>;

/// 언어 이탈 감지 결과 기본 골격. 시험 재료 정본.
pub(crate) fn drift_hit() -> DetectionHit {
    DetectionHit {
        category: DetectionCategory::LanguageDrift,
        signal: DetectionSignal::ScriptRatio {
            measured: 10,
            outside: 9,
        },
        evidence: "this is a long english sentence".to_owned(),
        rule: "language_drift_ratio".to_owned(),
        measured: Some("9/10".to_owned()),
    }
}

/// 본문 델타 하나.
pub(crate) fn chunk(text: &str) -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}

/// 프로덕션 델타 훅과 같은 모양. 조각마다 감시 태스크로 넘기고, 켬·꺼짐 분기를 맡음.
pub(crate) struct DeltaFeed {
    /// 켬 여부. 꺼져 있으면 감시로 넘기지 않음.
    enabled: bool,

    /// 감시 배선 손.
    wire: MonitorWire,
}

impl DeltaFeed {
    /// 감시 배선으로 훅을 만듦.
    pub(crate) fn new(enabled: bool, wire: MonitorWire) -> Self {
        Self { enabled, wire }
    }

    /// 조각 하나: 켜져 있으면 사본을 감시 태스크로 넘김. 표시는 밖 콜백이 맡음.
    pub(crate) fn on_delta(&self, chunk: &ChunkDelta) {
        if self.enabled {
            self.wire.send(chunk);
        }
    }
}

/// 프로덕션 훅 배선과 모은 델타 본문 목록 잠금 손을 함께 받음.
pub(crate) fn spawned_feed(enabled: bool) -> (DeltaFeed, SeenTexts) {
    let (collecting, seen) = collecting();
    let mut composite = CompositeMonitor::new();
    composite.push(collecting);
    let feed = DeltaFeed::new(enabled, MonitorWire::spawn(composite));
    (feed, seen)
}

/// 프로덕션 훅 배선과 모은 감지 결과·델타 본문 목록 잠금 손을 함께 받음.
pub(crate) fn spawned_detect_feed(enabled: bool) -> (DeltaFeed, SeenDetections, SeenTexts) {
    let (monitor, detected) = detecting();
    let (collecting, seen) = collecting();
    let mut composite = CompositeMonitor::new();
    composite.push(monitor);
    composite.push(collecting);
    let feed = DeltaFeed::new(enabled, MonitorWire::spawn(composite));
    (feed, detected, seen)
}

/// 늦은 감시를 붙여도 표시 경로의 지연이 늘지 않는지 재는 늦은 감시체.
pub(crate) struct SlowMonitor;

impl Monitor for SlowMonitor {
    /// 청크마다 잠깐 자고 감지 없음으로 답함.
    fn on_chunk(&mut self, _chunk: &ChunkDelta) -> Detection {
        std::thread::sleep(Duration::from_millis(5));
        Detection::None
    }

    /// 스텝 감시는 이 묶음 시험에서 쓰지 않음.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 모으는 감시체와 그 목록 잠금 손을 함께 받음.
pub(crate) fn collecting() -> (CollectingMonitor, SeenTexts) {
    CollectingMonitor::new()
}

/// 받은 델타 본문을 모으는 감시체. 모은 목록은 잠금 손으로 공유함.
pub(crate) struct CollectingMonitor {
    /// 모은 델타 본문 목록.
    seen: SeenTexts,
}

impl CollectingMonitor {
    /// 빈 목록으로 감시체를 만들고 그 목록 잠금 손도 함께 돌려줌.
    pub(crate) fn new() -> (Self, SeenTexts) {
        let seen: SeenTexts = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                seen: Arc::clone(&seen),
            },
            seen,
        )
    }
}

impl Monitor for CollectingMonitor {
    /// 받은 델타 본문을 목록에 모음.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        if let FieldText::Text(text) = &chunk.content {
            self.seen
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push(text.clone());
        }
        Detection::None
    }

    /// 스텝 감시는 이 묶음 시험에서 쓰지 않음.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 감지 모으는 감시체와 그 목록 잠금 손을 함께 받음.
pub(crate) fn detecting() -> (DetectingMonitor, SeenDetections) {
    DetectingMonitor::new()
}

/// 받은 델타마다 감지 결과를 목록에 모으는 감시체. 목록은 잠금 손으로 공유함.
pub(crate) struct DetectingMonitor {
    /// 모은 감지 결과 목록.
    seen: SeenDetections,
}

impl DetectingMonitor {
    /// 빈 목록으로 감시체를 만들고 그 목록 잠금 손도 함께 돌려줌.
    pub(crate) fn new() -> (Self, SeenDetections) {
        let seen: SeenDetections = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                seen: Arc::clone(&seen),
            },
            seen,
        )
    }
}

impl Monitor for DetectingMonitor {
    /// 대상 언어 밖 문자가 있으면 감지로 답하고 그 결과를 목록에 모음.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        let found = match &chunk.content {
            FieldText::Text(text) if text.contains(FOREIGN_MARK) => {
                Detection::Found(Box::new(drift_hit()))
            }
            _ => Detection::None,
        };
        self.seen
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .push(found.clone());
        found
    }

    /// 스텝 감시는 이 묶음 시험에서 쓰지 않음.
    fn on_step(&mut self, _tool_name: &str, _arguments: &serde_json::Value) -> Detection {
        Detection::None
    }
}

/// 대상 언어 밖 문자 표식. 감지 분기를 보는 시험 재료만 씀.
const FOREIGN_MARK: char = '漢';

/// 잠금 손 값을 복사해 꺼냄. 잠금이 깨져도 안을 그대로 씀.
pub(crate) fn lock_of(values: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    values
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}
