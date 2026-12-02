//! 승인 요청 동작 단위 타입. 사람이 읽는 설명과 명령 원문을 함께 묶음.
//! 문구 조립은 `approval::action`이 맡고, 이 파일은 데이터만 담음.

/// 확인 요청 동작 단위. 도구 이름이 아니라 동작으로 밝히는 데 씀.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalAction {
    /// 확인 요청 문구. 동작 단위를 밝힘.
    pub description: String,

    /// 확인 요청에 밝히는 명령 문자열 원문.
    pub command: String,

    /// 확인 요청에 밝히는 작업 디렉터리 원문.
    pub working_dir: String,
}
