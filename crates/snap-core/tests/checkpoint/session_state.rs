//! 배치 상태 저장 구조 확장 시험. `SessionState`에 체크포인트 요약(개수·최근 커밋)이 실린다.

use snap_core::consts::checkpoint::{CHECKPOINT_COMMIT_NAME, CHECKPOINT_KEEP_LIMIT};
use snap_core::tools::CheckpointStore;
use snap_core::tools::SessionState;

/// 기본 상태는 체크포인트가 0개이고 최근 커밋이 없다.
#[test]
fn default_state_has_empty_checkpoint_summary() {
    let state = SessionState::default();

    assert_eq!(state.checkpoints.count, 0, "기본 개수는 0");
    assert!(state.checkpoints.latest.is_none(), "기본 최근 커밋은 없음");
}

/// `refresh_checkpoints`는 저장소 목록을 요약으로 옮긴다.
#[test]
fn refresh_copies_store_summary() {
    let store = CheckpointStore::new();
    let mut state = SessionState::default();

    state.refresh_checkpoints(&store);

    assert_eq!(state.checkpoints.count, 0, "빈 저장소는 개수 0");
    assert!(
        state.checkpoints.latest.is_none(),
        "빈 저장소는 최근 커밋 없음"
    );
}

/// 저장소에 커밋을 넣으면 요약 개수·최근 커밋이 함께 갱신된다.
#[test]
fn refresh_reports_count_and_latest() {
    let store = CheckpointStore::new();
    store.record("first".to_string());
    store.record("second".to_string());

    let mut state = SessionState::default();
    state.refresh_checkpoints(&store);

    assert_eq!(state.checkpoints.count, 2, "개수는 2");
    assert_eq!(
        state.checkpoints.latest.as_deref(),
        Some("second"),
        "최근 커밋은 마지막 값"
    );
}

/// 상한을 넘기면 오래된 것부터 버리고 요약도 같은 개수를 본다.
#[test]
fn refresh_reflects_dropped_oldest() {
    let store = CheckpointStore::new();
    for index in 0..(CHECKPOINT_KEEP_LIMIT + 5) {
        store.record(format!("commit-{index}"));
    }

    let mut state = SessionState::default();
    state.refresh_checkpoints(&store);

    assert_eq!(
        state.checkpoints.count, CHECKPOINT_KEEP_LIMIT,
        "상한 개수만 남음"
    );
    assert_eq!(
        state.checkpoints.latest.as_deref(),
        Some(format!("commit-{}", CHECKPOINT_KEEP_LIMIT + 4).as_str()),
        "최근 커밋은 최신 값"
    );
}

/// 저장소 커밋 이름은 고정 값(`snap`)을 쓴다.
#[test]
fn commit_name_is_fixed() {
    assert_eq!(CHECKPOINT_COMMIT_NAME, "snap", "커밋 이름 고정");
}
