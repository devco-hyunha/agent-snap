//! 턴 취소. 현재 턴의 스트림만 끊고 대화 기록은 남김.
//! 토큰 감지와 끊김 결과만 맡고 세션 저장은 하지 않음.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use tokio_util::sync::CancellationToken;

use crate::locale::chat::CHAT_TURN_CANCELLED;

/// 턴 취소 상태. 취소 토큰과 함께 쓰이며, 매 턴 새로 만듦.
#[derive(Debug)]
pub struct TurnCancel {
    /// 루프와 도구 실행이 함께 듣는 취소 토큰.
    token: CancellationToken,

    /// 이번 턴에서 취소가 일어났는지. Ctrl+C 감지 지점에서도 함께 씀.
    cancelled: AtomicBool,
}

impl TurnCancel {
    /// 취소되지 않은 상태로 만듦.
    pub fn new() -> Self {
        Self {
            token: CancellationToken::new(),
            cancelled: AtomicBool::new(false),
        }
    }

    /// 루프 실행에 주입할 취소 토큰 참조.
    pub fn token(&self) -> &CancellationToken {
        &self.token
    }

    /// 현재 턴을 취소함. 스트림 읽기가 함께 듣다가 끊김.
    pub fn cancel(&self) {
        self.token.cancel();
        self.cancelled.store(true, Ordering::SeqCst);
    }

    /// 현재 턴이 취소됐는지.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// 취소 표시 문구. 로케일 키만 씀.
    pub fn notice(&self) -> &'static str {
        CHAT_TURN_CANCELLED.as_str()
    }
}

impl Default for TurnCancel {
    /// 기본값은 취소되지 않은 상태.
    fn default() -> Self {
        Self::new()
    }
}
