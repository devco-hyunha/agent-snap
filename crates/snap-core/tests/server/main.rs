//! 서버 시험 묶음. 인증은 판정·정책·헤더·자격 읽기로, 세션 라우트는
//! 가드·본문 변환·거부 상태·왕복으로, 스트리밍 표시는 가드·신호 변환·서식·왕복으로
//! 리스너 점화·Axum 배선은 점화 거부·토큰 수명·라우트 왕복으로 책임별 파일로 나눔.
//! 자식 프로세스 파일은 `auth_child` 타깃으로 따로 빌드되므로 여기서 쓰는 함수가 없다.
#![allow(dead_code)]

mod approval_approver;
mod approval_board;
mod approval_body;
mod approval_guard;
mod approval_routes;
mod body;
mod check;
mod credential;
mod credential_child;
mod credential_env;
mod guard;
mod header;
mod listener_ignite;
mod materials;
mod policy;
mod route_guards;
mod routes;
mod routes_roundtrip;
mod status;
mod stream_format;
mod stream_guard;
mod stream_route;
mod stream_signals;
mod token_policy;
mod workspace;
