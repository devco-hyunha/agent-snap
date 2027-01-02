//! 그림자 저장소 `git` 명령 호출. 크레이트 의존 없이 명령 실행만 맡음.
//!
//! 그림자 저장소는 "작업 폴더 밖" 전역 경로에 따로 있고(위치 계산은 `location` 정본),
//! 인덱스·고정 가지·`HEAD`가 모두 그 저장소 안에 있음. 프로젝트 `git` 저장소가
//! 있는 폴더에서도 프로젝트의 인덱스·`HEAD`·브랜치는 명령이 만지지 않음.
//! 기록은 작업 폴더 파일 전체를 고정 가지 커밋 하나에 담고,
//! 되돌리기는 그 커밋 파일을 작업 폴더에 덮어씀.

use std::path::Path;
use std::process::Command;

use crate::consts::checkpoint::CHECKPOINT_COMMIT_EMAIL;
use crate::consts::checkpoint::CHECKPOINT_COMMIT_NAME;
use crate::consts::checkpoint::CHECKPOINT_REF_NAME;

/// 현재 파일 상태를 커밋 하나로 기록하고 새 커밋 식별자를 돌려줌.
///
/// 고정 가지가 아직 없으면 저장소 생성 후 첫 커밋으로 시작.
/// `add`는 작업 폴더 파일을 대상으로 하지만 인덱스는 저장소 안 것이라
/// 프로젝트 저장소에 영향 없음. 실패하면 없음.
/// 기록 실패는 호출부가 조용히 넘어가게 두지 않음.
pub(crate) fn snapshot(store_dir: &Path, work_dir: &Path, message: &str) -> Option<String> {
    std::fs::create_dir_all(store_dir).ok()?;
    let parent = match head_ref(store_dir) {
        Some(parent) => parent,
        // 가지가 없으면 저장소를 만들고 부모 없는 커밋으로 시작.
        None => {
            ensure_repo(store_dir)?;
            String::new()
        }
    };
    if !run_work_tree(store_dir, work_dir, &["add", "-A", "--"]) {
        return None;
    }
    commit_current(store_dir, message, &parent)
        .then(|| head_ref(store_dir))
        .flatten()
}

/// 고정 가지 커밋의 파일 상태를 작업 폴더에 되돌림. 성공하면 참.
///
/// `git checkout <커밋> -- .`을 작업 폴더를 대상으로 실행해
/// 가지 커밋 파일을 작업 폴더에 덮어씀. 인덱스·`HEAD`는 저장소 안에
/// 있어 프로젝트 저장소와 함께 움직이지 않음.
pub(crate) fn restore(store_dir: &Path, work_dir: &Path) -> bool {
    let Some(commit) = head_ref(store_dir) else {
        return false;
    };
    restore_commit(store_dir, work_dir, &commit)
}

/// 지정한 그림자 커밋의 파일 상태를 작업 폴더에 되돌림.
pub(crate) fn restore_commit(store_dir: &Path, work_dir: &Path, commit: &str) -> bool {
    if commit.trim().is_empty() {
        return false;
    }
    run_work_tree(store_dir, work_dir, &["checkout", commit, "--", "."])
}

/// 지정한 그림자 커밋과 현재 작업 폴더 간 unified diff 문자열 생성.
pub(crate) fn diff_commit(store_dir: &Path, work_dir: &Path, commit: &str) -> Option<String> {
    if commit.trim().is_empty() {
        return None;
    }
    let git_dir = format!("--git-dir={}", store_dir.join(".git").display());
    let work_tree = format!("--work-tree={}", work_dir.display());
    let output = Command::new("git")
        .arg(git_dir)
        .arg(work_tree)
        .args(["diff", commit, "--"])
        .current_dir(store_dir)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// 그림자 저장소 커밋 목록(최신순 `(커밋 해시, 메시지)`) 조회.
pub(crate) fn list_commits(store_dir: &Path, limit: usize) -> Vec<(String, String)> {
    let count = limit.max(1).to_string();
    let Ok(output) = Command::new("git")
        .args(["log", "-n", &count, "--format=%H\t%s", CHECKPOINT_REF_NAME])
        .current_dir(store_dir)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (hash, subject) = line.split_once('\t')?;
            Some((hash.to_owned(), subject.to_owned()))
        })
        .collect()
}

/// 그림자 저장소가 아니면 만들고, 고정 가지를 아직 세우지 않음.
fn ensure_repo(dir: &Path) -> Option<()> {
    if head_ref(dir).is_some() {
        return Some(());
    }
    run(dir, &["init", "-q"]).then_some(())
}

/// 스테이징된 내용을 커밋으로 남기고 고정 가지를 새 커밋으로 옮김.
///
/// 부모 커밋은 인자로 주고, 비면 부모 없는 커밋(초기 커밋)으로 만듦.
/// `-c` 설정으로 서명을 끄고 작성자·커미터 신원을 명령 인자로 고정함.
/// 커미터 신원은 사용자 `git` 설정 의존 시 신원 없는 환경에서 실패함.
fn commit_current(dir: &Path, message: &str, parent: &str) -> bool {
    let author = format!("{CHECKPOINT_COMMIT_NAME} <{CHECKPOINT_COMMIT_EMAIL}>");
    let name_config = format!("user.name={CHECKPOINT_COMMIT_NAME}");
    let email_config = format!("user.email={CHECKPOINT_COMMIT_EMAIL}");
    let mut command = Command::new("git");
    command.args([
        "-c",
        "commit.gpgsign=false",
        "-c",
        &name_config,
        "-c",
        &email_config,
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        message,
        "--author",
    ]);
    command.arg(&author).current_dir(dir);
    let Ok(output) = command.output() else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    run(dir, &["update-ref", CHECKPOINT_REF_NAME, "HEAD"])
        && head_ref(dir).is_some_and(|head| head != parent)
}

/// 고정 가지가 가리키는 커밋 식별자. 저장소·커밋이 없으면 없음.
fn head_ref(dir: &Path) -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--verify", "-q", CHECKPOINT_REF_NAME])
        .current_dir(dir)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

/// `git` 명령 하나를 "작업 폴더 대상"으로 조용히 실행하고 성공 여부만 돌려줌.
///
/// `--git-dir`(그림자 저장소)와 `--work-tree`(작업 폴더)는 최상위 옵션이라
/// 서브명령보다 앞에 두는 자리. 뒤에 두면 `git`이 패스스펙으로 오해함.
/// 인덱스는 저장소 안 기본 자리라 프로젝트 저장소 `.git`은 명령이 만지지 않음.
fn run_work_tree(store_dir: &Path, work_dir: &Path, args: &[&str]) -> bool {
    let git_dir = format!("--git-dir={}", store_dir.join(".git").display());
    let work_tree = format!("--work-tree={}", work_dir.display());
    let mut command = Command::new("git");
    command.arg(git_dir).arg(work_tree);
    command.args(args).current_dir(store_dir);
    command.output().is_ok_and(|output| output.status.success())
}

/// `git` 명령 하나를 조용히 실행하고 성공 여부만 돌려줌.
fn run(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .is_ok_and(|output| output.status.success())
}
