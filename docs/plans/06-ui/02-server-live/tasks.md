# 06-2 서버 확장: 작업 목록

- 상태: done (2026-12-23, T1~T6·T-FIN 완료)
- 상위: [plan.md](plan.md) · [spec.md](spec.md)
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절. 이 문서에는 표를 다시 쓰지 않는다.

## T1: 세션·턴 실행 배선

- 근거: spec 2절, 결정 82(한 크레이트 fullstack).
- 범위: `POST /sessions`, `POST /sessions/{id}/turn`에서 `AgentLoop`를 실제로 돌린다. 기존 목업 스트림 경로는 저장된 실제 턴을 재생하게 하고, 실시간 SSE화와 이벤트 5종은 T2로 둔다.
- 금지: 클라이언트 코드, 승인 모델 변경.
- 확인: 턴이 실제로 실행되고 세션이 저장된다.
- 검증: `cargo build`, 서버 기동, `POST /sessions`, `POST /sessions/{id}/turn`.
- 확인: 게이트 3종(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, Windows·WSL 각 1회).

## T2: SSE 스트림(이벤트 5종·세션 커서)

- 근거: spec 2·3절, 결정 80(커서 관행).
- 범위: `GET /sessions/{id}/stream`. 이벤트 `assistant_text`·`tool_call`·`tool_result`·`approval_request`·`session_end`. 각 이벤트에 `after` 번호.
- 금지: 이벤트 형식 임의 변경(클라이언트와 함께 쓰는 계약).
- 확인: 델타가 순서대로 오고 `after` 번호가 증가한다.
- 검증: 서버 기동, SSE 스트림 수신, 이벤트 순서 확인.
- 확인: 게이트 3종(양쪽 OS 각 1회).

## T3: 복구(`Last-Event-ID`)

- 근거: spec 3절, 결정 80.
- 범위: `Last-Event-ID` 헤더로 끊긴 지점 이후만 재전송.
- 금지: 커서 권위 이중화(`after` 외 다른 순서 기준 추가 금지).
- 확인: 끊었다가 재접속하면 그 이후 이벤트만 온다.
- 검증: 연결 끊기 → 재접속 → 수신 이벤트 확인.
- 확인: 게이트 3종(양쪽 OS 각 1회).

## T4: 승인·interrupt

- 근거: spec 2·3절, 결정 77(`Approval` 5종)·80(interrupt).
- 범위: `POST /sessions/{id}/approval`(승인·거부), `POST /sessions/{id}/interrupt`(실행 멈춤·상태 저장), `GET /approvals`.
- 금지: 승인 모델 변경, interrupt로 세션 종료.
- 확인: 승인 요청이 스트림에 오고 회신하면 턴이 재개된다. interrupt 후 상태가 남는다.
- 검증: 승인 요청 수신, 선택 회신, interrupt 응답 확인.
- 확인: 게이트 3종(양쪽 OS 각 1회).

## T5: 중간 지시 큐(queue-if-active)

- 근거: spec 2절, 결정 83·88.
- 범위: `POST /sessions/{id}/message`. 큐 깊이 설정(기본 5), 초과 거부 + 스트림 이벤트, 턴 끝 앞부터 전달.
- 금지: 큐 만료 시각 규칙 추가(결정 88에서 단순화함), 진행 중 취소(interrupt와 섞지 않음).
- 확인: 실행 중 지시가 큐에 쌓이고 다음 턴에 전달된다. 초과하면 거부 이벤트가 간다.
- 검증: 큐 적재, 턴 끝 전달, 큐 초과 거부 확인.
- 확인: 게이트 3종(양쪽 OS 각 1회).

## T6: 모니터링 연결

- 근거: spec 4절, 상위 06 계획 「서버 연동」.
- 범위: `crates/snap-core/src/monitor/` 이벤트를 스트림에 얹고 감사 기록 파일에 남긴다.
- 금지: 실시간 감사 외 기능, 감시가 표시 경로를 막는 것.
- 확인: 스트림에 감시 이벤트가 있고 감사 기록이 남는다.
- 검증: 모니터링 이벤트 스트림 수신, 감사 기록 파일 확인.
- 확인: 게이트 3종(양쪽 OS 각 1회).

## T-FIN: 구조 점검

- 범위: 커밋되지 않은 모든 작업 파일을 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: -
- 테스트: 없음.
- 검증: 파일·함수·폴더 단위로 책임·100줄 트리거·분리 판단 확인.
- 확인: 구조 점검 표 작성(`docs/tasks/06/02-server-live/T-FIN-structure-check.md`).

## 잔여

- 없음. T-FIN 구조 점검 위반 5건(major 1·minor 4)과 `audit/` 접두 되풀이는 2026-12-23 보정에서 모두 해소했다(상세: `docs/reviews/06/02-server-live/T-FIN-report.md` "조치됨" 표시).
- 06-3에 넘길 자리: 06-2가 확정한 서버 계약(클라이언트가 붙는 엔드포인트 7종·스트림 이벤트 9종)은 `docs/plans/06-ui.md` 「잔여」 절과 코드 `crates/snap-core/src/server/stream/live_contract.rs`가 정본이고, 이 문서는 그대로 따른다.
- 남긴 판단(잔여로 넘기지 않음): 제품 배선의 감사 가리기가 빈 목록으로 시작한다(알고 있는 키 1차 가리기가 비어 어림 가리기만 걸린다). 05 관행 `turn_event_log`와 같은 수준이라 06-2 범위 밖으로 두었다. 근거: `docs/reviews/06/02-server-live/T6-review.md` 참고 메모.

## 테스트 계획

- 단위: 큐 적재·거부, 세션 커서 증가, interrupt 상태 저장을 각각 단위 테스트로 확인한다.
- 통합: 모의 클라이언트로 턴 실행 → 스트림 수신 → 승인 회신 → 중간 지시 → interrupt → 복구 흐름을 한 시나리오로 확인한다.
- 감사: 모니터링 이벤트가 감사 기록에 남는지 확인한다.

## DoD

- 서버가 실시간 에이전트 실행을 SSE로 스트림한다(델타·도구·승인·세션 종료).
- 세션 커서(`after`)와 `Last-Event-ID` 복구가 동작한다.
- 승인 5종 요청·회신과 interrupt가 동작한다.
- 중간 지시가 큐에 쌓이고 턴 끝 다음 턴에 전달된다. 큐 초과(기본 5)는 거부 이벤트를 받는다.
- 모니터링 이벤트가 스트림과 감사 기록 양쪽에 남는다.
- 게이트 3종(Windows·WSL 각 1회) 통과.
- 리뷰 PASS.
