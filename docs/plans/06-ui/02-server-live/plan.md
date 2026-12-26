# 06-2 서버 확장: 상세 기획

- 상태: done (2026-12-23, T1~T6·T-FIN 리뷰 PASS, feature/agent-ui 병합 완료)
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 06-1 재현 대상 분석
- 브랜치: `feature/agent-server-live`

## 목적

기존 `snap server`(Axum 라우팅·토큰 인증·TLS·목업 스트림)를 본 서버로 승격한다. 실시간 에이전트 실행을 SSE로 스트림하고, 중간 지시·interrupt·연결 복구를 받는다. 06-3 클라이언트가 붙을 엔드포인트를 여기서 확정한다.

## 근거(선행 계획 잔여)

- 상위 06 계획 「서버 연동」 절(결정 75~78 계승, 결정 80 관행 추가)을 이 세부 계획이 받는다.
- 선행 06-1 분석 결과(`docs/tasks/06/01-study-inspect/T2-compare.md`): 18종 전원가 가진 최소 스펙과 지시 주입 관행.
- 기존 `crates/snap-core/src/server/`(Axum 라우팅·토큰 인증·TLS·목업 스트림)를 본 서버로 승격한다.
- 리서치: `.local/research/2026-12-21-06-monitor-stream.md`(SSE 커서·interrupt·복구 관행, Kaitoi·Qwen·render, 열람 확인분).

## 범위(In)

- `POST /sessions`: 새 세션 생성(설정·작업 디렉터리).
- `POST /sessions/{id}/turn`: 새 턴 시작(프롬프트·컨텍스트). `AgentLoop`를 실제로 실행한다(목업 스트림 경로가 저장된 실제 턴을 재생. 실시간 SSE화·이벤트 5종은 T2).
- `GET /sessions/{id}/stream`: SSE 실시간 스트림. 이벤트 5종(`assistant_text` 델타·`tool_call`·`tool_result`·`approval_request`·`session_end`).
- 세션 커서: 각 이벤트에 증가하는 `after` 번호를 붙인다(결정 80).
- 복구: `Last-Event-ID` 헤더로 끊긴 지점 이후 재전송(결정 80).
- `POST /sessions/{id}/approval`: 도구 승인·거부(snap `Approval` 5종, 결정 77).
- `POST /sessions/{id}/interrupt`: 실행 멈춤과 상태 저장(결정 80).
- `POST /sessions/{id}/message`: 중간 지시 queue-if-active(결정 83). 큐 깊이는 설정(결정 88, 기본 5). 초과 지시는 거부하고 이유를 스트림 이벤트로 알린다. 큐 지시는 턴이 끝날 때마다 앞부터 다음 턴에 전달한다.
- `GET /approvals`: 현재 승인 대기 목록.
- 모니터링 연결: `crates/snap-core/src/monitor/` 이벤트를 스트림에 얹고 실시간 감사 기록을 남긴다(OnTrack·AAE 관행).

## 비범위(Out)

- 클라이언트 UI(06-3이 받는다).
- 우측 패널(06-4), 음성(06-5), `snap ui` 통합(06-6).
- Take control·Computer Use(결정 89).
- context-mode 상태 블록·Hindsight 관측 통합(1차는 결정 71·73 유지).

## 설계 요약

- 서버는 `crates/snap-core/src/server/`에서 확장한다. 라우팅·인증·TLS는 결정 75~78을 그대로 쓴다.
- 턴 실행은 `AgentLoop`를 서버가 소유하고, 실행 중 생긴 이벤트를 SSE 채널로 내보낸다. 목업 스트림 경로(`stream_route`의 저장된 턴 재생)는 실제 실행으로 대체한다.
- 중간 지시 큐는 세션당 하나이고, 큐 상태(몇 개 쌓였는지·거부 이유)를 스트림 이벤트로 알린다.
- 모니터링은 감시 이벤트를 감사 기록 파일과 SSE 스트림 양쪽에 남긴다.
- 금지: 06-1 분석 재실행, 클라이언트 코드, 07~10 기능.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| `docs/plans/06-ui.md` | 「서버 연동」 절(결정 75~78) | 토큰 인증·TLS·SSE+POST 승인 계승 | 확인 (2026-12-22) | 결정 75~78 |
| `crates/snap-core/src/server/` | 기존 라우팅·토큰 인증·TLS·목업 스트림 | 목업 스트림을 실제 실행으로 대체 | 확인 (2026-12-22) | 결정 82 |
| `.local/research/2026-12-21-06-monitor-stream.md` | SSE 커서·interrupt·복구 관행 | 세션 커서(`after`), `Last-Event-ID` 복구 | 확인 (2026-12-22) | 결정 80 |
| `docs/tasks/06/01-study-inspect/T2-compare.md` | 18종 지시 주입 관행 | queue-if-active, 큐 깊이 설정 | 확인 (2026-12-22) | 결정 83·88 |

## 리스크

- `AgentLoop`를 서버에서 직접 돌리면 세션당 프로세스·취소 경로가 새로 생긴다. 04 세션 저장과 승인자 인터페이스를 계승해 지점수를 늘리지 않는다.
- SSE 복구 시 이벤트 순서가 어긋나면 대화가 꼬인다. `after` 번호를 단일 권위로 두고 시험으로 확인한다.
- 큐 초과 거부 문구가 사용자 언어 규칙(한자·외국어 금지)을 지켜야 한다.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 세션·턴 실행 배선(`AgentLoop` 실실행, 목업 스트림 경로가 저장된 실제 턴을 재생) | 클라이언트 코드 | 본 서버 턴 실행 | `cargo build`, `POST /sessions`, `POST /sessions/{id}/turn` |
| T2 | SSE 스트림(이벤트 5종, 세션 커서 `after`) | 이벤트 형식 임의 변경 | 실시간 스트림 | 서버 기동, SSE 수신, 이벤트 순서 확인 |
| T3 | 복구(`Last-Event-ID` 재전송) | 커서 권위 이중화 | 복구 동작 | 연결 끊었다가 재접속, 이후 이벤트 수신 |
| T4 | 승인·interrupt(`Approval` 5종, 상태 저장) | 승인 모델 변경 | 승인 POST·interrupt | 승인 요청 수신, 선택 회신, interrupt 응답 |
| T5 | 중간 지시 큐(queue-if-active, 설정 기본 5) | 큐 만료 시각 규칙 추가 | 큐 동작 | 큐 적재, 턴 끝 전달, 초과 거부 |
| T6 | 모니터링 연결(스트림 `monitor_detected` + 감사 기록 파일 `.audit.jsonl`) | 실시간 감사 외 기능 | 모니터링 스트림·감사 기록 | 감사 기록 확인 |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 커밋되지 않은 모든 파일 표 작성 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `crates/snap-core/src/server/session/routes.rs` | 확장(턴 실행) | 진행(T1·T4) |
| `crates/snap-core/src/server/stream/routes.rs` | 확장(SSE 스트림·세션 커서·`Last-Event-ID` 복구) | done(T2·T3) |
| `crates/snap-core/src/server/approval/routes.rs` | 확장(승인 요청·회신, interrupt) | 진행(T4) |
| `crates/snap-core/src/server/listener/routes.rs` | 확장(중간 지시 큐 라우트 배선) | 진행(T4, 큐는 T5) |
| `crates/snap-core/src/server/session/queue_board.rs` | 중간 지시 큐 적재·한도·가져 감 | done(T5) |
| `crates/snap-core/src/server/session/queue_types.rs` | 지시 라우트 문맥·거부·결과 모양 | done(T5) |
| `crates/snap-core/src/server/session/queue_body.rs` | 지시 요청 본문 해석 | done(T5) |
| `crates/snap-core/src/server/session/queue_reject.rs` | 지시 거부 상태 코드 표 | done(T5) |
| `crates/snap-core/src/server/session/routes_queue.rs` | 지시 라우트 배선 | done(T5) |
| `crates/snap-core/src/server/session/queued_prompt.rs` | 큐 지시와 원본 과제의 이어 붙임 | done(T5) |
| `crates/snap-core/src/server/mod.rs` | 확장(모니터링 연결) | 진행(T6) |
| `crates/snap-core/src/server/audit/types.rs` | 감사 한 줄 데이터 모양 | done(T6) |
| `crates/snap-core/src/server/audit/line.rs` | 감사 한 줄 json 조립 | done(T6) |
| `crates/snap-core/src/server/audit/store.rs` | 감사 파일 경로·쓰기 | done(T6) |
| `crates/snap-core/src/server/audit/recorder.rs` | 감사 호출 순서·단계 번호 | done(T6) |
| `crates/snap-core/src/server/audit/broadcaster.rs` | 감시 이벤트를 스트림+감사 양쪽 배선 | done(T6) |
| `docs/tasks/06/02-server-live/T1-server-turn.md` | 라운드 보고 | done |
| `docs/tasks/06/02-server-live/T2-server-stream.md` | 라운드 보고 | done |
| `docs/tasks/06/02-server-live/T3-server-recovery.md` | 라운드 보고 | done |
| `docs/tasks/06/02-server-live/T4-approval-interrupt.md` | 라운드 보고 | 진행(구현 완료, 리뷰 보정 중) |
| `docs/tasks/06/02-server-live/T5-instruction-queue.md` | 라운드 보고 | 진행(구현 완료, 리뷰 대기) |
| `docs/tasks/06/02-server-live/T6-monitor-stream.md` | 라운드 보고 | 진행(구현 완료, 리뷰 대기) |
| `docs/tasks/06/02-server-live/T-FIN-structure-check.md` | 구조 점검 표 | 계획 |

## DoD

- 서버가 실시간 에이전트 실행을 SSE로 스트림한다(델타·도구·승인·세션 종료).
- 세션 커서(`after`)와 `Last-Event-ID` 복구가 동작한다.
- 승인 5종 요청·회신과 interrupt가 동작한다.
- 중간 지시가 큐에 쌓이고 턴 끝 다음 턴에 전달된다. 큐 초과(기본 5)는 거부 이벤트를 받는다.
- 모니터링 이벤트가 스트림과 감사 기록 양쪽에 남는다.
- 게이트 3종(Windows·WSL 각 1회) 통과.
- 리뷰 PASS.
