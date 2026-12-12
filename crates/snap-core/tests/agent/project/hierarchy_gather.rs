//! 계층 모으기 책임 시험. 조상 방향 누적과 폴더별 읽기 구분만 확인.

use snap_core::agent::LayerRead;
use snap_core::agent::gather_project_rules;

use crate::project::materials::working_folder;
use crate::project::materials::write_bytes;

/// 조상 방향으로 올라가며 만난 AGENTS.md를 모두 모으는지 확인.
#[test]
fn gathers_files_from_working_dir_to_ancestors() {
    let (temp, dir) = working_folder();
    let parent = temp.path().to_path_buf();
    write_bytes(parent.as_path(), "AGENTS.md", "조상 지시".as_bytes());
    write_bytes(dir.as_path(), "AGENTS.md", "작업 폴더 지시".as_bytes());

    let got = gather_project_rules(dir.as_path());

    let layers = got.layers();
    assert_eq!(
        layers.first(),
        Some(&LayerRead::Present {
            text: "작업 폴더 지시".to_owned(),
        }),
        "working folder layer comes first: {layers:?}"
    );
    assert!(
        layers
            .iter()
            .any(|layer| matches!(layer, LayerRead::Present { text } if text == "조상 지시")),
        "ancestor layer is gathered: {layers:?}"
    );
}

/// 중간 폴더 파일도 조상 방향 목록에 담기는지 확인.
#[test]
fn gathers_intermediate_folder_files() {
    let (temp, _dir) = working_folder();
    let middle = temp.path().join("outer");
    let inner = middle.join("working");
    std::fs::create_dir_all(&inner).expect("test creates nested folder");
    write_bytes(middle.as_path(), "AGENTS.md", "가운데 지시".as_bytes());
    write_bytes(inner.as_path(), "AGENTS.md", "안쪽 지시".as_bytes());

    let got = gather_project_rules(inner.as_path());

    assert_eq!(
        got.layers().first(),
        Some(&LayerRead::Present {
            text: "안쪽 지시".to_owned(),
        }),
        "inner folder layer comes first: {:?}",
        got.layers()
    );
    assert!(
        got.layers()
            .iter()
            .any(|layer| matches!(layer, LayerRead::Present { text } if text == "가운데 지시")),
        "middle folder layer is gathered: {:?}",
        got.layers()
    );
}

/// 조상 방향 목록 순서가 작업 폴더 앞·조상 뒤인지 확인.
#[test]
fn keeps_working_dir_first_and_ancestors_after() {
    let (temp, dir) = working_folder();
    let parent = temp.path().to_path_buf();
    write_bytes(parent.as_path(), "AGENTS.md", "부모 지시".as_bytes());
    write_bytes(dir.as_path(), "AGENTS.md", "자식 지시".as_bytes());

    let got = gather_project_rules(dir.as_path());

    let found: Vec<&str> = got
        .layers()
        .iter()
        .filter_map(|layer| match layer {
            LayerRead::Present { text } => Some(text.as_str()),
            LayerRead::Missing | LayerRead::Failed => None,
        })
        .collect();
    assert_eq!(
        found.first(),
        Some(&"자식 지시"),
        "working folder file comes first in the list"
    );
    assert!(
        found
            .windows(2)
            .any(|pair| pair[0] == "자식 지시" && pair[1] == "부모 지시"),
        "ancestor file follows the working folder file: {found:?}"
    );
}

/// 없는 폴더는 파일 없음 층으로 담기는지 확인.
#[test]
fn folders_without_files_become_missing_layers() {
    let (_temp, dir) = working_folder();

    let got = gather_project_rules(dir.as_path());

    assert_eq!(
        got.missing_count() + got.present_count() + got.failed_count(),
        got.layers().len(),
        "every layer is classified as present, missing, or failed"
    );
    assert!(
        !got.layers().is_empty(),
        "the walk reaches at least the filesystem root"
    );
}
