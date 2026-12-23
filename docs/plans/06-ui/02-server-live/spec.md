# 06-2 서버 확장: 상세 명세

- 상태: done (2026-12-23, AC 1~8 충족)
- 상위: [plan.md](plan.md)

## AC

1. Given 서버가 떠 있고, When `POST /sessions`로 세션을 만들고 `POST /sessions/{id}/turn`을 보내면, `AgentLoop`가 실제로 돌고 목업 스트림이 대신 응답하지 않는다.
2. Given 실행 중인 턴, When `GET /sessions/{id}/stream`으로 연결하면, 이벤트 5종이 `after` 번호 순서대로 도착한다.
3. Given 스트림이 끊긴 지점, When `Last-Event-ID`를 붙여 재접속하면, 그 이후 이벤트만 도착한다(이전 이벤트 재전송 없음).
4. Given 승인 요청, When `POST /sessions/{id}/approval`로 승인·거부를 보내면, 턴이 승인 결과대로 이어간다(snap `Approval` 5종 전부).
5. Given 실행 중, When `POST /sessions/{id}/interrupt`를 보내면, 실행이 멈추고 멈춘 지점이 상태 저장으로 남는다.
6. Given 실행 중, When `POST /sessions/{id}/message`를 큐 깊이(기본 5) 안으로 보내면, 큐에 쌓이고 턴이 끝날 때 앞부터 다음 턴에 전달된다.
7. Given 큐가 가득 찼을 때, When 새 지시를 보내면, 거부되고 그 이유가 스트림 이벤트로 도착한다.
8. Given 감시 이벤트, When 턴이 돌면, 그 이벤트가 스트림과 감사 기록 양쪽에 남고 표시 경로를 막지 않는다.

## 1. 계승(결정 75~78)

기존 `crates/snap-core/src/server/`의 아래를 그대로 쓴다.

- 토큰 인증: 헤더 `Authorization: Bearer <token>`.
- TLS: 루프백 평문, 외부(IP·도메인) 수신은 설정으로 켤 때만 TLS(결정 76·77 방향).
- 수신 주소·포트: `snap.jsonc` 설정. 자격 파일은 `credentials.jsonc`(커밋 금지).
- 라우팅: Axum 유지(결정 78).

## 2. 엔드포인트

- `POST /sessions`: 새 세션 생성(설정·작업 디렉터리).
- `POST /sessions/{id}/turn`: 새 턴 시작(프롬프트·컨텍스트). `AgentLoop`를 실제로 실행한다.
- `GET /sessions/{id}/stream`: SSE 실시간 스트림.
  - 헤더: `Authorization: Bearer <token>`, `Last-Event-ID: <cursor>`(복구).
  - 이벤트 5종: `assistant_text`(델타), `tool_call`, `tool_result`, `approval_request`, `session_end`.
  - 각 이벤트에 증가하는 `after` 번호를 붙인다(결정 80).
- `POST /sessions/{id}/approval`: 도구 승인·거부(snap `Approval` 5종, 결정 77).
- `POST /sessions/{id}/interrupt`: 실행을 멈추고 상태를 남긴다.
- `POST /sessions/{id}/message`: 중간 지시(queue-if-active, 결정 83).
  - 큐 깊이는 설정(결정 88, 기본 5).
  - 초과 지시는 거부하고 이유를 스트림 이벤트로 알린다.
  - 큐 지시는 턴이 끝날 때마다 앞부터 다음 턴에 전달한다(만료 시각 규칙은 두지 않는다).
- `GET /approvals`: 현재 승인 대기 목록.

## 3. 스트림 관행(리서치 계승)

- 세션 커서: `after` 번호가 순서와 지점의 권위다. 클라이언트는 이 번호로 복구한다.
- 복구: `Last-Event-ID`로 끊긴 지점 이후만 재전송한다. 이전 이벤트를 다시 보내지 않는다.
- interrupt: 스트림 중 interrupt 요청을 받아 실행을 멈추고, 멈춘 지점을 상태 저장으로 남긴다.

## 4. 모니터링 연결

- `crates/snap-core/src/monitor/`의 감시 이벤트를 스트림에 얹는다(OnTrack·AAE 관행).
- 실시간 감사: 각 단계·도구 호출·상태 변화를 감사 기록으로 남긴다.
- 감시가 표시 경로를 막지 않는다(05 관행 계승).

## 5. 금지

- 클라이언트 UI 코드(06-3이 받는다).
- 우측 패널·음성·`snap ui` 통합(06-4~06-6).
- 목업 데이터를 합성해 재생하는 경로 유지 금지. T1은 실제 실행 결과를 저장·재생하고, 실시간 SSE화는 T2.
- Take control·Computer Use(결정 89).
- context-mode 상태 블록·Hindsight 관측 통합(1차는 결정 71·73 유지).
- 07~10 기능.

## 6. 검증

- 실제 실행: `POST /sessions` → `POST /sessions/{id}/turn` → SSE 스트림에 델타가 순서대로 온다.
- 도구 호출: 스트림에 `tool_call`·`tool_result`가 표시된다.
- 중간 지시: 실행 중 `POST /sessions/{id}/message` → 큐에 쌓이고 턴 끝 다음 턴에 전달된다. 큐 초과(기본 5)는 거부 이벤트가 간다.
- interrupt: 스트림 중 interrupt 요청 → 실행이 멈추고 상태가 남는다.
- 복구: 연결을 끊었다가 `Last-Event-ID`로 재접속 → 그 이후 이벤트만 수신한다.
- 승인: `approval_request` 이벤트가 오고, 선택을 POST로 회신하면 턴이 재개된다.
- 모니터링: 감사 기록 파일에 단계·도구 호출이 남는다.
- 게이트 3종: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(Windows·WSL 각 1회).
