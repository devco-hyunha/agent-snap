//! 지시 파일 색인 시험 묶음. 스캔·색인 조립·감지·보존·본문 로드·토글·재주입을 책임별 파일로 나눔.
#![allow(dead_code)]

pub(crate) mod assemble;
pub(crate) mod body_load;
pub(crate) mod detect;
pub(crate) mod preserve;
pub(crate) mod reinject;
pub(crate) mod scan;
pub(crate) mod toggle;
