//! 웹 검색 호출 상한 판정. 세션 단위 호출 수를 원자 칸에 세고 상한을 넘는지 확인.

use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use crate::consts::search_web::WEB_SEARCH_CALL_LIMIT;

/// 웹 검색 호출 상한 판정기. 도구 객체가 함께 들고 세션 단위 호출 수를 감쌈.
#[derive(Default)]
pub(crate) struct CallLimit {
    /// 세션 안에서 부른 횟수. 스레드 사이에서 함께 쓰이므로 원자 칸으로 감쌈.
    calls: AtomicUsize,
}

impl CallLimit {
    /// 빈 판정기 상수 칸. 상수 초기화에 씀.
    /// 원자 셀은 흐름 안에서만 쓰이므로 상수 초기화가 안전함.
    #[allow(clippy::declare_interior_mutable_const)]
    pub(crate) const NEW: Self = Self {
        calls: AtomicUsize::new(0),
    };

    /// 호출을 하나 세고 상한을 넘었는지 돌려줌. 넘으면 참.
    pub(crate) fn exceed(&self) -> bool {
        let count = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
        count > WEB_SEARCH_CALL_LIMIT
    }
}
