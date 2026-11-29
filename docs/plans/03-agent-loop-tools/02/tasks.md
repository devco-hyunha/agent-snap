# 03-2 작업 계획

- 상태: 완료 (T1 r2 PASS, T2 r3 PASS 2026-11-29. T3 구조 점검 잔여 1건(R1 `run.rs` 책임 동거)은 T4로 구현 → r1 미달 major 2·minor 4 → 보정 → r2 미달 minor 1 → 근거 보정·코드 확정. 03-2 작업 전체 리뷰 r3 미달 minor 2건 → 문서·독스트링 보정·코드 확정. 커밋·병합 완료 가정(`feature/agent` 기준). 리뷰 기록 `docs/reviews/03/03-2-t1-r2.md`·`03-2-t2-r3.md`·`03-2-t4-r1-r2.md`·`03-2-full-r3.md`)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 루프 골격·1안 경로
- 근거: 연구 기록 '03-2 루프 반복 상한' 절, '03-2·03-4 도구 호출 형식과 제약 생성' 절.
- 범위: 시스템 프롬프트 조립 골격, 메시지 기록, 1안 왕복(`tools`·`tool_calls`·`role: tool`), 반복 상한·종료 조건, 인자 JSON 해석·복구, 기본 온도 0.
- 금지: 2안 조립 본문, 3안 브리지, 파일 도구·run_command 본문, 백그라운드 wake.
- 확인: 모의 서버로 왕복, 깨진 인자 JSON 복구, 상한 도달 표시.
- 검증: 게이트 3종.

### T2 폴백 연결 지점
- 범위: 미지원 감지 인터페이스, 4x 판별, 전환 후보 기록 자리.
- 금지: 2안 조립 본문, 본문 글자·`type` 판별.
- 확인: 4x 판별과 전환 후보 기록, 이유 있는 오류.
- 검증: 게이트 3종.

### T3 구조 점검 (미커밋 작업 파일 전수)
- 상태: 완료 (표 32종 채움·잔여 1건 이관. 기록 `docs/tasks/03/02-agent-loop/T3-structure-check.md`)
- 범위: 03-2가 만든 파일 전수(`src/agent/`, `src/consts/agent.rs`, `src/locale/*/agent.rs`, `src/consts/mod.rs`, `src/consts/request.rs`, `src/locale/mod.rs`, `src/locale/ko/mod.rs`, `src/locale/en/mod.rs`, `src/tools/registry/list.rs`, `tests/agent/`)를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/02-agent-loop/T3-structure-check.md`의 구조 점검 표

## 잔여 (T3 구조 점검 이관분)

- 상태: T4 구현 완료 (r1 미달 major 2·minor 4 → 보정 → r2 미달 minor 1 → 근거 기록 보정·코드 확정 2026-11-29. HARNESS 9절로 r3 재리뷰는 열지 않음. 기록 `docs/tasks/03/02-agent-loop/T4-residual-fix.md`, 리뷰 기록 `docs/reviews/03/03-2-t4-r1-r2.md`)

| 번호 | 대상 | 위반 사유 | 할 일 |
|---|---|---|---|
| R1 | `crates/snap-core/src/agent/run.rs` | `send`가 `ChatRequest` 필드 조립을 루프 진행과 한 파일에 동거. 114줄로 100줄 트리거 열림 | 요청 본문 조립을 별도 파일(예: `src/agent/chat_request.rs`)로 옮기고 `src/agent/mod.rs`의 `mod` 선언·재수출과 참조 경로를 함께 고친다. 코드 변경은 잔여에서 수행하고 게이트 3종으로 확인한다 |

## 테스트 계획
02가 만든 모의 서버 재료를 재사용해 네트워크 없이 확인한다. 실제 엔드포인트 확인은 03-10 스모크로 미룬다.

## DoD
AC 1~5 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.