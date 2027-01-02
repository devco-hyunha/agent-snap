//! 경량 SJC 출처 검증 및 `AttemptState`/`ConstraintRegistry` 영속 단위 시험.

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::compact::AttemptState;
use snap_core::agent::chat::compact::ConstraintRegistry;
use snap_core::agent::chat::compact::PersistedCompactState;
use snap_core::agent::chat::compact::load_compact_state;
use snap_core::agent::chat::compact::save_compact_state;
use snap_core::agent::chat::compact::verify_summary_sources;
use tempfile::tempdir;

#[test]
fn sjc_passes_grounded_paths_and_rejects_hallucinated_paths() {
    let source = vec![RecordedMessage::new(
        Role::User,
        "crates/snap-core/src/lib.rs에서 E0382 오류 수정 필요",
        &[],
    )];
    let good = "## 목표\ncrates/snap-core/src/lib.rs E0382 수정";
    let bad = "## 목표\ncrates/snap-core/src/fake_file.rs E9999 수정";
    assert!(verify_summary_sources(good, &source).grounded);
    let verdict = verify_summary_sources(bad, &source);
    assert!(!verdict.grounded);
    assert!(
        verdict
            .ungrounded
            .contains(&"crates/snap-core/src/fake_file.rs".to_owned())
    );
    assert!(verdict.ungrounded.contains(&"E9999".to_owned()));
}

#[test]
fn compact_state_persists_attempts_and_constraints() {
    let dir = tempdir().unwrap();
    let mut attempts = AttemptState::new();
    attempts.record_attempt(12);
    let mut constraints = ConstraintRegistry::new();
    let msgs = vec![RecordedMessage::new(
        Role::User,
        "반드시 테스트를 통과해야 합니다",
        &[],
    )];
    constraints.collect_from(&msgs, &["반드시"]);
    let state = PersistedCompactState {
        attempts,
        constraints,
    };
    save_compact_state(dir.path(), "sess-p", &state).unwrap();
    let loaded = load_compact_state(dir.path(), "sess-p");
    assert_eq!(loaded, state);
}
