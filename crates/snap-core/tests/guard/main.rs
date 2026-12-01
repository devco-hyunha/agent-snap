//! 경로 경계·차단 시험 묶음. 경계 거부·차단 읽기쓰기·차단 목록검색·`.env` 계열을 책임별 폴더로 나눔.
#![allow(dead_code)]

#[path = "../common/approver.rs"]
mod approver;
#[path = "../common/materials.rs"]
mod shared;

mod block;
mod boundary;
mod env;
mod exclude;
mod materials;
