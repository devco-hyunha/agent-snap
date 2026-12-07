//! 체크포인트 목록 상태 시험. 기록·상한 초과 버림을 확인한다.

use snap_core::consts::checkpoint::CHECKPOINT_KEEP_LIMIT;
use snap_core::tools::CheckpointStore;

/// 커밋 하나를 기록하면 목록 끝에 쌓인다.
#[test]
fn record_appends_commits_in_order() {
    let store = CheckpointStore::new();

    store.record("aaa".to_owned());
    store.record("bbb".to_owned());

    assert_eq!(store.snapshot(), vec!["aaa", "bbb"], "기록 순서대로 쌓임");
    assert_eq!(
        store.latest().as_deref(),
        Some("bbb"),
        "직전 기록은 최근 커밋"
    );
}

/// 보존 개수 상한을 넘기면 오래된 것부터 버린다.
#[test]
fn record_drops_oldest_over_limit() {
    let store = CheckpointStore::new();

    for index in 0..(CHECKPOINT_KEEP_LIMIT + 10) {
        store.record(format!("commit-{index}"));
    }

    let commits = store.snapshot();
    assert_eq!(
        commits.len(),
        CHECKPOINT_KEEP_LIMIT,
        "상한을 넘지 않음: {}",
        commits.len()
    );
    assert_eq!(
        commits.first().map(String::as_str),
        Some("commit-10"),
        "가장 오래된 10개가 버려짐"
    );
    assert_eq!(
        commits.last().map(String::as_str),
        Some(format!("commit-{}", CHECKPOINT_KEEP_LIMIT + 9).as_str()),
        "최근 커밋은 남음"
    );
}

/// 상한 이하에서는 아무것도 버리지 않는다.
#[test]
fn record_keeps_all_within_limit() {
    let store = CheckpointStore::new();

    store.record("only".to_owned());

    assert!(!store.is_empty(), "기록 뒤 목록이 참");
    assert_eq!(store.len(), 1, "상한 이하에서는 개수가 그대로");
}
