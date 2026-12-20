//! 감시 도달 시험. 켬·꺼짐에 따라 델타 사본이 감시 태스크에 도달하거나 가지 않음을 확인.
//! 프로덕션 조립(설정→감시 조합→감시 태스크)을 코어 정본으로 재현.

#[path = "../src/chat_monitor/mod.rs"]
#[allow(dead_code)] // 시험에선 배선 훅만 쓰고 나머지는 쓰지 않음
mod chat_monitor;
#[path = "../src/wiring_pass.rs"]
#[allow(dead_code)] // 배선 훅이 참조하는 감싼기 선택 모듈이라 함께 읽어 둠
mod wiring_pass;

mod materials;

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::monitor::Detection;
use snap_core::monitor::Monitor;

use chat_monitor::delta_hook::DeltaMonitorHook;
use chat_monitor::delta_hook::delta_monitor_hook_with_set;
use materials::CHUNK_COUNT;
use materials::SeenTexts;
use materials::chunk;
use materials::locked;

/// 프로덕션 배선 조합이 켜진 훅에서 델타가 감시 태스크에 도달함.
/// 프로덕션 조립(설정→`chunk_monitor_set`→감시 태스크)을 코어 정본으로 재현해 확인.
#[tokio::test(flavor = "current_thread")]
async fn enabled_hook_sends_delta_to_monitor_task() {
    let (mut hook, seen) = feed(true);

    for index in 0..CHUNK_COUNT {
        hook.on_delta(&chunk(&format!("{index}가")));
    }
    yield_to_monitor().await;

    let texts = locked(&seen);
    assert_eq!(
        texts.len(),
        CHUNK_COUNT,
        "켜짐에서는 조각 수만큼 감시 태스크에 도달: {}",
        texts.len()
    );
}

/// 프로덕션 배선 조합이 꺼진 훅에서는 델타가 감시 태스크에 가지 않음.
#[tokio::test(flavor = "current_thread")]
async fn disabled_hook_sends_nothing_to_monitor_task() {
    let (mut hook, seen) = feed(false);

    for index in 0..CHUNK_COUNT {
        hook.on_delta(&chunk(&format!("{index}가")));
    }
    yield_to_monitor().await;

    assert!(
        locked(&seen).is_empty(),
        "꺼짐에서는 감시 태스크에 조각이 가지 않음"
    );
}

/// 감시 태스크가 돌 시간 확보.
pub async fn yield_to_monitor() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

/// 프로덕션 감시 조합에 모으는 감시체를 함께 넣고 훅 배선 조립.
fn feed(enabled: bool) -> (DeltaMonitorHook, SeenTexts) {
    let seen: SeenTexts = Arc::new(Mutex::new(Vec::new()));
    let mut set = snap_core::monitor::CompositeMonitor::new();
    set.push(CollectingMonitor {
        seen: Arc::clone(&seen),
    });
    let hook = delta_monitor_hook_with_set(enabled, set, |_| {});
    (hook, seen)
}

/// 모으는 감시체와 잠금 손을 들고 프로덕션 훅 배선 조립.
struct CollectingMonitor {
    /// 모은 델타 본문 목록.
    seen: SeenTexts,
}

/// 받은 델타 본문을 목록에 모으는 감시체.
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
    fn on_step(
        &mut self,
        _tool_name: &str,
        _arguments: &serde_json::Value,
    ) -> Detection {
        Detection::None
    }
}