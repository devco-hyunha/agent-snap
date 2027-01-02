//! 자체 최소 LSP 클라이언트 선언과 재수출.
//! 진단·심볼 메서드와 `Content-Length` 프레임만.

pub(crate) mod auto_diag;
pub(crate) mod client;
pub(crate) mod frame;
pub(crate) mod pool;
mod pool_types;
pub(crate) mod servers;
pub(crate) mod session;
