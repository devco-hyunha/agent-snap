# 결정 104: 설정 읽기·쓰기 서버 창구 신설 (2026-12-26 사용자 선택)

## 결정

- 서버에 설정 창구 둘을 신설한다.
  - `GET /settings`: 현재 적용된 설정 값을 JSON으로 돌려준다.
  - `POST /settings`: 설정 값을 받아 기존 설정 파일(`snap.jsonc`)에 쓴다.
- 열쇠는 서버 상수(`crates/snap-core/src/consts/server.rs`)에 두고, 프론트는 그 상수를 그대로 쓴다.
- 범위: 큐 깊이(`agent.queue_depth`)·옵트인 설정(음성 정제·슬립 방지)까지. 설정 파일 형식은 바꾸지 않는다.
- **2026-12-26 정정(결정 107)**: 서버 설정 타입에 음성 정제·슬립 방지 자리가 실제로 없어, 이번 판은 큐 깊이만 창구를 세운다.
- 인증은 다른 세션 라우트와 같은 방식(Bearer 키)을 쓴다.

## 이유

06-3 T13은 "적용된 설정을 보여주고 토글하면 파일에 반영한다"가 완료 조건이다(결정 98). 서버에 읽기·쓰기 창구가 없어 계획 규칙(서버 추가는 결정으로 먼저 세운다)에 따라 멈춤으로 올렸고, 사용자가 신설을 결정했다.

## 적용 대상

- `docs/plans/06-ui/03-dioxus-client/plan.md`·`spec.md` 4절, `tasks.md` T13
- `docs/tasks/06/03-dioxus-client/T13-settings.md`
- 서버: `crates/snap-core/src/server/listener/routes.rs`, `crates/snap-core/src/consts/server.rs`
- 프론트: `ui/src/features/settings/`(설정 화면)

## 관련

결정 98(설정 표시·변경), 결정 88(큐 깊이), 결정 87(옵트인), 결정 76·77(설정 파일)