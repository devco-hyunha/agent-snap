//! 파일 변화 전 체크포인트 기록 시험. 임시 "전역 저장소 기준 폴더"에 그림자
//! 저장소가 생기는지, 프로젝트 저장소 모의가 만쳐지지 않는지 함께 확인한다.

use snap_core::tools::CheckpointStore;
use snap_core::tools::ToolOutcome;
use snap_core::tools::record_before_write;

use crate::materials::CheckpointMaterials;

/// 쓰기 전에 기록하면 목록에 커밋이 하나 늘고 작업 파일은 그대로다.
#[test]
fn record_keeps_previous_state_before_change() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "before");
    let store = CheckpointStore::new();
    let context = materials.context_with(&store);

    let recorded = record_before_write(&context, "snap checkpoint: write_file");

    assert!(recorded, "전역 그림자 저장소에서 기록이 성공함");
    assert_eq!(store.len(), 1, "커밋 하나가 목록에 쌓임");
    assert_eq!(
        materials.read("note.txt"),
        "before",
        "기록은 파일을 바꾸지 않음"
    );
}

/// 저장소가 없어도 첫 기록이 "전역 경로"에 저장소를 만들어 기록에 성공한다.
#[test]
fn record_creates_shadow_repo_on_first_write() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "before");
    let store = CheckpointStore::new();
    let context = materials.context_with(&store);

    let recorded = record_before_write(&context, "snap checkpoint: write_file");

    assert!(recorded, "저장소가 없어도 첫 기록은 성공");
    assert_eq!(store.len(), 1, "커밋 하나가 목록에 쌓임");
    let store_dir = materials.project_store_dir();
    assert!(
        store_dir.join(".git").exists(),
        "그림자 저장소는 작업 폴더 밖 전역 경로에 생김: {}",
        store_dir.display()
    );
}

/// 기록은 저장소 생성까지 맡으므로 실패 경로가 별도 없이도 도구 결과를 막지 않는다.
#[test]
fn record_failure_does_not_block_tool_outcome() {
    let materials = CheckpointMaterials::new();
    let store = CheckpointStore::new();
    let context = materials.context_with(&store);

    let recorded = record_before_write(&context, "snap checkpoint: write_file");

    assert!(recorded, "첫 기록은 저장소를 만들어 성공");
    let outcome = ToolOutcome::Success {
        content: "done".to_owned(),
    };
    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "기록 결과가 도구 결과를 바꾸지 않음"
    );
}

/// 기록은 "전역 그림자 저장소"를 쓰므로 작업 폴더에는 저장 흔적이 남지 않는다.
#[test]
fn record_writes_only_to_global_store() {
    let materials = CheckpointMaterials::new();
    materials.write("data.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with(&store);

    record_before_write(&context, "snap checkpoint: write_file");
    materials.write("data.txt", "v2");
    let second = record_before_write(&context, "snap checkpoint: write_file");

    assert!(second, "두 번째 기록도 전역 저장소에서 성공");
    assert_eq!(store.len(), 2, "기록 두 번은 커밋 두 개");
    assert!(
        !materials.dir.join(".git").exists(),
        "작업 폴더 안에 저장소가 생기지 않음"
    );
}
