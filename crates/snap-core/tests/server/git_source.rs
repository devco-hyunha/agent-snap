//! git 소스 해피패스 시험. 임시 폴더의 모의 저장소에서 changed_paths·head_content·
//! working_content가 실제 git 결과와 맞는지 확인한다. 사용자 저장소에는 영향이 없음.

use std::path::Path;
use std::process::Command;

use snap_core::server::diff::git_source::changed_paths;
use snap_core::server::diff::git_source::head_content;
use snap_core::server::diff::git_source::working_content;

/// 변경 목록: 바뀐 파일과 지운 파일이 목록에 오른다. 추적 없는 새 파일은 오지 않음.
#[test]
fn changed_paths_lists_moded_and_deleted_files() {
    let repo = mock_repo();
    let dir = repo.path();
    write_file(dir, "mod.txt", "v1\n");
    write_file(dir, "gone.txt", "bye\n");
    commit_all(dir, "base");
    write_file(dir, "mod.txt", "v2\n");
    std::fs::remove_file(dir.join("gone.txt")).expect("test deletes file");
    write_file(dir, "untracked.txt", "new\n");

    let paths = changed_paths(dir);

    assert!(paths.contains(&"mod.txt".to_owned()), "moded file listed");
    assert!(
        paths.contains(&"gone.txt".to_owned()),
        "deleted file listed"
    );
    assert!(
        !paths.contains(&"untracked.txt".to_owned()),
        "untracked file not listed by git diff HEAD"
    );
}

/// 이전 내용: HEAD 시점 내용은 현재 워킹 트리 내용과 별개로 돌아온다.
#[test]
fn head_content_returns_committed_version() {
    let repo = mock_repo();
    let dir = repo.path();
    write_file(dir, "a.txt", "v1\n");
    commit_all(dir, "first");
    write_file(dir, "a.txt", "v2\n");

    assert_eq!(head_content(dir, "a.txt"), "v1\n");
    assert_eq!(working_content(dir, "a.txt"), "v2\n");
}

/// 새 파일 경계: HEAD에 없던 파일의 이전 내용은 빈 문자열로 온다.
#[test]
fn head_content_of_new_file_is_empty() {
    let repo = mock_repo();
    let dir = repo.path();
    write_file(dir, "base.txt", "base\n");
    commit_all(dir, "base");
    write_file(dir, "untracked.txt", "new\n");

    assert_eq!(head_content(dir, "untracked.txt"), "");
}

/// 삭제 경계: 워킹 트리에서 지운 파일의 현재 내용은 빈 문자열로 온다.
#[test]
fn working_content_of_deleted_file_is_empty() {
    let repo = mock_repo();
    let dir = repo.path();
    write_file(dir, "gone.txt", "bye\n");
    commit_all(dir, "with file");
    std::fs::remove_file(dir.join("gone.txt")).expect("test deletes file");

    assert_eq!(working_content(dir, "gone.txt"), "");
    assert!(
        changed_paths(dir).contains(&"gone.txt".to_owned()),
        "deleted file listed as changed"
    );
}

/// 임시 폴더에 git 모의 저장소를 만든다. 임시 폴더는 드롭 때 함께 지워진다.
#[allow(clippy::expect_used)]
fn mock_repo() -> tempfile::TempDir {
    let repo = tempfile::tempdir().expect("test creates temp folder");
    run_git(repo.path(), &["init", "-q"]);
    repo
}

/// 워킹 트리의 모든 변경을 커밋한다.
#[allow(clippy::expect_used)]
fn commit_all(dir: &Path, message: &str) {
    run_git(dir, &["add", "-A"]);
    run_git(
        dir,
        &[
            "-c",
            "user.name=snap-test",
            "-c",
            "user.email=snap-test@snap.local",
            "commit",
            "-q",
            "-m",
            message,
        ],
    );
}

/// 시험용 폴더에 파일을 쓴다.
#[allow(clippy::expect_used)]
fn write_file(dir: &Path, name: &str, content: &str) {
    std::fs::write(dir.join(name), content).expect("test writes file");
}

/// 모의 저장소에서 git 명령을 실행하고 성공을 확인한다.
#[allow(clippy::expect_used)]
fn run_git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("test runs git");
    assert!(
        output.status.success(),
        "git {args:?} succeeds in mock repo"
    );
}
