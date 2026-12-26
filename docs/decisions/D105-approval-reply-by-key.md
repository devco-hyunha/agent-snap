# 결정 105: 승인 회신은 승인 열쇠로 한다 (2026-12-26 사용자 선택)

## 결정

- 승인 회신은 **승인 열쇠로 지정한다**. 실시간 스트림이 보내는 `approval_request` 이벤트에는 승인 열쇠(`key`)가 이미 담겨 있고, 그 열쇠로 결정하는 창구가 서버에 있다.
  - `POST /approval/{key}/decision` — 열쇠로 지정해 결정한다. (`DECISION_ROUTE_PATH`)
  - `GET /approval/waiting` — 대기 목록 조회. (`WAITING_ROUTE_PATH`)
- 프론트 승인 카드는 스트림이 준 열쇠를 그대로 써서 `/approval/{key}/decision`에 `{ "decision": "allow" | "deny" }`를 보낸다.
- 세션 단위 회신 창구(`POST /sessions/{id}/approval`, 열쇠 없이 세션의 첫 대기 건에 결정)는 여러 대기 건을 구분하지 못하므로 승인 카드에서 쓰지 않는다. 창구는 서버에 그대로 두고, 프론트는 열쇠 창구만 쓴다.

## 이유

서버 승인 목록은 대기 건을 열쇠로 관리한다(`server/approval/board.rs`). 승인 요청 알림에 열쇠를 함께 싣고(`approval_request` 이벤트의 `key`), 결정도 열쇠로 받는다. 세션 단위로 열쇠 없이 보내면 첫 대기 건에만 결정이 걸린다(2026-12-26 실사에서 확인). 사용자가 열쇠 지정을 결정했다.

## 적용 대상

- `docs/tasks/06/03-dioxus-client/T8-approval-card.md`
- 프론트: `ui/src/features/chat/state/approval-actions.ts`, `ui/src/features/chat/components/chat-view.tsx`
- 계획 문서: `docs/plans/06-ui/03-dioxus-client/spec.md` 5절 승인 항목

## 관련

결정 12(승인 요청·회신), 결정 36(승인 목록 한도), 06-2 T6~T7(승인 이벤트), 결정 102(첨부)