//! 스트림 시험 골격 선언. 상태 계약·열기 창구·payload·가리기·오류 가리기·전송 통합 시험을 파일로 나눔.
//! `mod stream;` 묶음 재료를 바깥에서도 쓰도록 `pub`으로 엶.

mod contract;
pub mod echo;
pub mod open;
pub mod payload;
mod redact;
mod transport;
