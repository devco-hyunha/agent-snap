# 결정 107: 설정 서버 창구는 큐 깊이만 읽고 쓴다 (2026-12-26 정정)

## 결정

- 결정 104가 세운 설정 서버 창구(`GET`/`POST /settings`)의 범위를 **큐 깊이(`agent.queue_depth`)만**으로 좁힌다.
- 음성 정제·슬립 방지는 서버 설정에 해당 자리가 아직 없어 이번 판에서 제외한다. 프론트 토글은 표시만 하고 서버 저장은 하지 않는다.
- 정본 문서(`docs/decisions/D104-settings-read-write-routes.md`)에 이 정정을 함께 남긴다.
- **범위 확장 정정 (2027-01-02)**: 09-integration에서 슬립 방지(`prevent_sleep`·`sleep_prevent_supported`)·언어(`language`)를 `/settings` 범위로 확장한다(결정 127·128 근거, 2027-01-02 사용자 확인).

## 이유

결정 104를 세울 때 "옵트인 설정(음성 정제·슬립 방지)"을 함께 넣겠다고 적었지만, 서버 설정 타입(`config::types::AgentSettings`)에 해당 자리가 실제로 없습니다. 없는 값을 읽고 쓰려면 서버 구조를 먼저 바꿔야 하므로, 이번 판은 존재하는 큐 깊이만 창구를 세우고 나머지는 정정 결정으로 남깁니다.

## 적용 대상

- `docs/decisions/D104-settings-read-write-routes.md`
- 서버: `crates/snap-core/src/server/listener/routes.rs`
- 프론트: `ui/src/features/settings/`

## 관련

결정 104(설정 서버 창구), 결정 87(옵트인), 결정 88(큐 깊이), 결정 98(설정 표시·변경)