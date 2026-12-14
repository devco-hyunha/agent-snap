//! 세션 저장·이어 가기 시험 묶음. 저장을 왕복·거부·가리기·지표·병행·지목으로 책임별 파일로 나눔.
#![allow(dead_code)]

mod address_locale_keys;
mod address_scope;
mod metrics;
mod parallel;
mod redact_approx;
mod redact_known;
mod resume_broken;
mod round_trip;
mod turn_record;
mod workspace;
