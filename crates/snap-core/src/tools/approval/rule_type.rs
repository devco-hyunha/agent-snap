//! 승인 규칙 3열 데이터 타입. 규칙 정의와 판정 결과는 함께 담는 데이터만 둠.

/// 규칙 한 행의 열 값. `action`·`resource`·`effect` 세 문자열만 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleRow {
    /// 동작 단위. 명령 실행·쓰기·도구 호출 등 사람이 읽는 동작 이름.
    pub action: String,

    /// 대상 패턴. 명령 접두·도구 이름 등 짧은 패턴만 받음.
    pub resource: String,

    /// 결과. `allow`·`ask`·`deny` 셋 중 하나.
    pub effect: String,
}

/// 규칙 판정 결과. 규칙 테이블이 도구에 되돌려 주는 답.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleVerdict {
    /// 규칙이 허락함.
    Allow,

    /// 규칙이 확인을 요청함.
    Ask,

    /// 규칙이 거부함.
    Deny,
}
