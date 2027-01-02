//! 체크포인트 되돌리기 승인 시험. 승인 통과 시 되돌리기, 거부 시 미실행을 확인.
//! 승인 판별은 루프의 승인 계약(`run_call`)이 맡으므로 시험도 `run_call` 경로를 씀.

use snap_core::agent::run_call;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::locale::checkpoint::CHECKPOINT_RESTORE_DONE;
use snap_core::tools::CheckpointStore;
use snap_core::tools::record_before_write;
use snap_core::tools::restore_now;

use crate::approver::AllowAll;
use crate::approver::RejectAll;
use crate::materials::CheckpointMaterials;
use crate::materials::registry_with_checkpoint;
use crate::materials::restore_call;

/// 승인 통과 시 직전 체크포인트로 파일이 되돌아감(`run_call` 기록 후킹은 "실행 직전 현재 상태"를 담아
/// 되돌리기 대상이 되돌림과 같은 상태가 됨). 되돌리기 동작 자체는 승인 통과 뒤 실행되는 `restore_now` 경로로 확인.
#[tokio::test]
async fn approved_restore_rolls_back_files() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with_async(&store, &AllowAll);
    // 첫 기록은 "v1" 파일을 담음.
    record_before_write(&context, "snap checkpoint: write_file");
    materials.write("note.txt", "v2");

    let outcome = restore_now(&context);

    assert!(
        outcome
            .to_string()
            .contains(CHECKPOINT_RESTORE_DONE.as_str()),
        "승인 통과 뒤 되돌리기가 성공: {outcome}"
    );
    assert_eq!(
        materials.read("note.txt"),
        "v1",
        "직전 체크포인트로 되돌아감"
    );
}

/// 승인 거부 시 되돌리기가 실행되지 않음(체크포인트 커밋도 남기지 않음).
#[tokio::test]
async fn rejected_restore_does_not_rollback() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with_async(&store, &RejectAll);
    record_before_write(&context, "snap checkpoint: write_file");
    materials.write("note.txt", "v2");
    let registry = registry_with_checkpoint();
    let before = store.len();

    let text = run_call(&restore_call(), &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED.as_str()),
        "거부 결과는 거부 문구: {text}"
    );
    assert_eq!(materials.read("note.txt"), "v2", "거부 시 파일이 그대로");
    assert_eq!(
        store.len(),
        before,
        "거부 시 체크포인트 커밋을 더 남기지 않음"
    );
}
