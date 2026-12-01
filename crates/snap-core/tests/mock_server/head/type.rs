//! 응답 머리 타입 정의. 상태 코드와 헤더만 담음.

/// 응답 머리 부분. 상태 코드와 헤더.
#[derive(Debug)]
pub(crate) struct Head {
    /// 응답 상태 코드.
    pub(crate) status: u16,

    /// 받은 응답 헤더.
    pub(crate) headers: Vec<(String, String)>,
}
