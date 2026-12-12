//! 승인 요청 동작 단위 타입. 사람이 읽는 설명과 명령 원문, 규칙 매칭 키를 함께 묶음.
//! 문구 조립은 `approval::action`이 맡고, 이 파일은 데이터만 담음.

/// 확인 요청 동작 단위. 규칙 매칭은 `action_key`·`tool_name`, 화면 표시는 `description`이 맡음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalAction {
    /// 확인 요청 문구. 승인 화면 표시용 동작 단위(로케일 문구).
    pub description: String,

    /// 규칙 매칭용 동작 단위 영문 고정 키(`consts::rules`의 `RULE_ACTION_*`).
    pub action_key: String,

    /// 규칙 `resource` 축과 비교할 도구 이름(등록 목록 조회 키).
    pub tool_name: String,

    /// 확인 요청에 밝히는 명령 문자열 원문.
    pub command: String,

    /// 확인 요청에 밝히는 작업 디렉터리 원문.
    pub working_dir: String,
}
