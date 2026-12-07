//! `ask_user` 시험 묶음. 질문 문구·배치 기록 대기·대화형 대기·계획 모드 통과·등록을 책임별 파일로 둔다.
//! 폴더·설정·승인자 재료는 다른 시험 묶음과 같은 `../common/` 정본을 경로나열로 씀.
//! 공통 재료에 있는 이 시험이 안 쓰는 항목은 미사용 경고 대신 묶음 단위 허용으로 둔다(다른 시험 트리 관례).

#![allow(dead_code)]

#[path = "../common/approver.rs"]
mod approver;
#[path = "../common/materials.rs"]
mod materials;

mod batch;
mod confirmation_link;
mod context_shaping;
mod fake_approver;
mod interactive;
mod plan_mode_pass;
mod question_text;
mod registry_entry;
