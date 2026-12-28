//! 체크포인트 시험 묶음. 기록·되돌리기 승인·상한 초과 버림·차단 규칙 회피·상태 확장을 책임별 파일로 둠.
//! `git` 명령을 쓰는 시험은 임시 폴더의 모의 저장소만 쓰고, 실제 사용자 저장소에는 영향이 없음.

mod approver;
mod materials;

mod block_rule;
mod record;
mod restore_approval;
mod restore_modes;
mod session_state;
mod state_store;
