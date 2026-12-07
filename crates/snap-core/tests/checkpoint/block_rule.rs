//! 체크포인트 저장 위치 규정 시험.
//! 그림자 저장소는 "작업 폴더 밖" 전역 경로에 생기고, 프로젝트 `git` 저장소가
//! 있는 폴더에서도 프로젝트의 인덱스·`HEAD`·브랜치는 움직이지 않는다(무접촉).
//! 차단 목록 회피 규칙과 "전역 경로는 임시 폴더 주입" 원칙을 함께 확인한다.

use snap_core::tools::CheckpointStore;
use snap_core::tools::is_blocked_file;
use snap_core::tools::record_before_write;
use snap_core::tools::restore_now;

use crate::materials::CheckpointMaterials;

/// 기록 뒤 작업 폴더 안에는 저장소 흔적(`.git`)이 남지 않는다.
#[test]
fn record_leaves_no_repo_in_working_dir() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with(&store);

    record_before_write(&context, "snap checkpoint: write_file");

    let global_root = materials.global_root();
    assert!(
        global_root.exists(),
        "전역 기준 폴더 아래 저장소 기본 폴더가 생김: {}",
        global_root.display()
    );
    assert!(
        !materials.dir.join(".git").exists(),
        "작업 폴더 안에는 `.git`이 생기지 않음"
    );
}

/// 프로젝트 `git` 저장소 모의가 있어도 기록·되돌리기가 프로젝트 저장소를 만지지 않는다.
#[test]
fn project_repo_is_untouched() {
    let materials = CheckpointMaterials::new();
    materials.init_project_repo();
    // 빈 저장소에는 인덱스 파일이 없으므로, 프로젝트 쪽에서 파일 하나를
    // 스테이징해 인덱스를 만든 뒤 그 사본을 비교 기준으로 삼는다.
    materials.write("tracked.txt", "p1");
    let status = std::process::Command::new("git")
        .args(["add", "tracked.txt"])
        .current_dir(&materials.dir)
        .output()
        .expect("test stages project file");
    assert!(status.status.success(), "프로젝트 파일 스테이징 성공");
    let head_before = materials.project_head_text();
    let index_before = materials.project_index_bytes();
    materials.write("note.txt", "v1");

    let store = CheckpointStore::new();
    let context = materials.context_with(&store);
    record_before_write(&context, "snap checkpoint: write_file");
    materials.write("note.txt", "v2");
    let outcome = restore_now(&context);

    assert!(
        outcome.to_string().contains("되돌렸습니다"),
        "되돌리기가 성공: {outcome}"
    );
    assert_eq!(materials.read("note.txt"), "v1", "작업 파일은 되돌려짐");
    assert_eq!(
        materials.project_head_text(),
        head_before,
        "프로젝트 `HEAD`는 그대로"
    );
    assert_eq!(
        materials.project_index_bytes(),
        index_before,
        "프로젝트 인덱스는 그대로"
    );
    assert!(
        !materials.project_store_dir().starts_with(&materials.dir),
        "그림자 저장소는 작업 폴더 밖에 있음"
    );
}

/// 그림자 저장소 위치는 "임시 기준 폴더 주입"을 따르므로 실제 사용자 홈에 쓰지 않는다.
#[test]
fn store_uses_injected_global_root_not_real_home() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with(&store);

    record_before_write(&context, "snap checkpoint: write_file");

    let store_dir = materials.project_store_dir();
    let root = materials.global_root();
    assert!(
        store_dir.starts_with(&root),
        "저장소는 주입된 전역 기본 폴더 아래: {}",
        store_dir.display()
    );
}

/// `.env` 계열 파일 이름은 그대로 차단된다(차단 규칙 자체는 유지).
#[test]
fn env_files_remain_blocked() {
    assert!(
        is_blocked_file(std::path::Path::new(".env")),
        ".env는 계속 차단"
    );
    assert!(
        is_blocked_file(std::path::Path::new(".env.local")),
        ".env 접두는 계속 차단"
    );
}
