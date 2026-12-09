//! MCP 확장 시험 묶음. 선언 파싱·읽기, 승인 모드 결합, 등록 참여, 쓰기·명령 승인 경로를 책임별 파일로 둠.
//! 이중 시대 폴백은 자식 프로세스 재료(레거시 서버)를 씀. 네트워크 없이 확인.
#![allow(dead_code)] // 공용 승인자 재료의 미사용 함수는 다른 묶음이 씀.

#[path = "../common/approver.rs"]
mod common_approver;

#[path = "../web/approver.rs"]
mod write_approver;

mod approve_writes;
mod dual_era;
mod load;
mod materials;
mod mode_rules;
mod modes;
mod parse;
mod register;
