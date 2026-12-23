//! 실시간 감사 기록 모듈. 단계·도구 호출·상태 변화를 감사 파일에 남기는 자리.
//! 줄 데이터는 `types`, 줄 json 조립은 `line`, 파일 쓰기는 `store`,
//! 호출 순서와 단계 세기는 `recorder`가 맡는다.

pub mod broadcaster;
pub mod line;
pub mod recorder;
pub mod store;
pub mod types;

pub use broadcaster::MonitorBroadcaster;
pub use recorder::AuditRecorder;
pub use types::AuditLine;
