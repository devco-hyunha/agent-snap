//! 모델 연산 시험 묶음. 파일별로 나눔. 재료는 엔드포인트 연산과 공유.
mod add;
mod comment;
mod hidden;
mod keep;
#[path = "../endpoint_ops/materials.rs"]
mod materials;
mod notfound;
mod reject;
mod remove;
mod update;
