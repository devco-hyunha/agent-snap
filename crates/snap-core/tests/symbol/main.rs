//! 심볼 도구 시험 묶음. 위치 탐색·상한 잘림·폴백·경계 차단·쓰기 승인 경로를 책임별 파일로 둠.
//! 쓰기 도구의 체크포인트 기록은 임시 설정 폴더 아래 그림자 저장소만 쓰고, 실제 저장소에는 영향이 없음.

mod approver;
mod materials;

mod boundary;
mod boundary_git;
mod constants;
mod diagnostics_timeout;
mod fallback;
mod languages;
mod locate;
mod overview;
mod reject_gate;
mod rename_gate;
mod replace_gate;
mod severities;
mod truncation;
mod write_flags;
