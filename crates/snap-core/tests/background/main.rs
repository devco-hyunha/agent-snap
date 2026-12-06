//! 점검 경로 시험 묶음. 점검 시각 계산·판단·실행 경로·전 구간을 책임별 파일로 나눔.
//! 점검 판 재료(시계·설정·임시 판)는 `materials`, 점검 대상 셸 명령은 `commands`가 맡음.
//! 승인자 재료는 다른 시험 묶음과 같은 `../common/approver.rs` 정본을 경로나열로 씀.

#![allow(dead_code)] // 공용 승인자 재료의 미사용 함수는 다른 묶음이 씀.

#[path = "../common/approver.rs"]
mod materials_approver;

mod check;
mod commands;
mod full_cycle;
mod materials;
mod tick;
mod wake;
