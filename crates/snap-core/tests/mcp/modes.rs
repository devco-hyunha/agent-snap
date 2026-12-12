//! 서버 승인 모드 3종 판별 시험. 모드 이름→모드 값, 모드×쓰기 힌트→승인 대상,
//! 표 밖 모드 이름의 기본값 확인.

use snap_core::tools::mcp::approval_mode::ServerApprovalMode;
use snap_core::tools::mcp::approval_mode::approval_target;
use snap_core::tools::mcp::approval_mode::mode_of_name;

/// 모드 이름 세 가지가 각각 모드 값으로 옮음. 표 밖 값은 허용 목록.
#[test]
fn mode_names_map_to_modes() {
    assert_eq!(
        mode_of_name("allow_list"),
        ServerApprovalMode::AllowList,
        "허용 목록 이름은 허용 목록 모드"
    );
    assert_eq!(
        mode_of_name("ask_writes"),
        ServerApprovalMode::AskWrites,
        "쓰기 물어봄 이름은 쓰기 물어봄 모드"
    );
    assert_eq!(
        mode_of_name("ask_all"),
        ServerApprovalMode::AskAll,
        "전부 물어봄 이름은 전부 물어봄 모드"
    );
    assert_eq!(
        mode_of_name("something-else"),
        ServerApprovalMode::AllowList,
        "표 밖 값은 기본 모드(허용 목록)"
    );
    assert_eq!(
        mode_of_name(""),
        ServerApprovalMode::AllowList,
        "빈 이름도 기본 모드"
    );
}

/// 허용 목록 모드: 읽기 도구는 자동 통과, 쓰기 도구만 승인 대상.
#[test]
fn allow_list_targets_only_writes() {
    assert!(
        !approval_target(ServerApprovalMode::AllowList, false),
        "허용 목록에서 읽기 도구는 자동 통과"
    );
    assert!(
        approval_target(ServerApprovalMode::AllowList, true),
        "허용 목록에서 쓰기 도구는 승인 대상"
    );
}

/// 쓰기 물어봄 모드: 읽기 도구는 자동 통과, 쓰기 도구만 승인 대상.
#[test]
fn ask_writes_targets_only_writes() {
    assert!(
        !approval_target(ServerApprovalMode::AskWrites, false),
        "쓰기 물어봄에서 읽기 도구는 자동 통과"
    );
    assert!(
        approval_target(ServerApprovalMode::AskWrites, true),
        "쓰기 물어봄에서 쓰기 도구는 승인 대상"
    );
}

/// 전부 물어봄 모드: 도구와 무관하게 전부 승인 대상.
#[test]
fn ask_all_targets_everything() {
    assert!(
        approval_target(ServerApprovalMode::AskAll, false),
        "전부 물어봄에서 읽기 도구도 승인 대상"
    );
    assert!(
        approval_target(ServerApprovalMode::AskAll, true),
        "전부 물어봄에서 쓰기 도구도 승인 대상"
    );
}
