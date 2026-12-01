# 03-2 에이전트 루프·호출 형식 1안: 상세 기획

- 상태: 완료 (T1 r2 PASS, T2 r3 PASS 2026-11-29. T3 구조 점검 잔여 1건(R1 `run.rs` 책임 동거) → T4 구현 → r1 미달 major 2·minor 4 → 보정 → r2 미달 minor 1 → 근거 보정·코드 확정. 03-2 작업 전체 리뷰 r3 미달 minor 2건 → 문서·독스트링 보정·코드 확정(HARNESS 9절로 r4 재리뷰는 열지 않음). PR #20으로 `feature/agent` 병합 완료. 리뷰 기록 `docs/reviews/03/03-2-t1-r2.md`·`03-2-t2-r3.md`·`03-2-t4-r1-r2.md`·`03-2-full-r3.md`)
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-1](../01-tool-trait/plan.md) (완료·r2 PASS 2026-11-29, T2 구조 점검·잔여 R1·R2(T3)까지 확정, PR #18로 `feature/agent` 병합)

## 목적

03-1의 `Tool` 트레이트를 쓰는 에이전트 루프 골격을 만든다. 호출 형식 1안(OpenAI `tools`/`tool_calls`) 기본 경로에서 도구 호출 → 결과 전달 → 최종 답 왕복을 돈다.

## 범위(In)

- 시스템 프롬프트 조립 골격, 메시지 기록, 도구 호출 해석, 도구 결과 전달, 반복 상한, 종료 조건.
- 1안 경로: 매 요청에 `tools`를 싣고, 응답의 `tool_calls`를 순서대로 실행하고, 결과를 `role: tool` + `tool_call_id`로 기록에 덧붙임.
- 미지원 감지 인터페이스와 4xx 판별(결정 25의 선언 우선·`auto` 감지 규칙의 뼈대). 2안 폴백 본문은 03-4에서 만든다.
- 인자 JSON 해석과 복구 시도, 실패 시 짧은 오류를 모델에 돌려주기(arXiv 2609.07370).
- 기본 온도 0.

## 비범위(Out)

- 2안 텍스트 폴백 본문: 03-4.
- 3안 execute 브리지: 03-8.
- 파일 도구·run_command 본문: 03-3·03-6.
- 백그라운드 wake 전달: 03-9.

## 설계 근거

- OpenAI 함수 호출 형식: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-2·03-4 도구 호출 형식과 제약 생성' 절의 'OpenAI 호환 형식'·'도구 미지원 서버·모델' 항목.
- 작은 모델 신뢰성(2609.07370): 인자 JSON 복구·저온. 상세: 같은 파일 '03-2·03-4 도구 호출 형식과 제약 생성' 절의 '작은 모델의 도구 호출 신뢰성' 항목.
- 결정 25: 1안 기본, 전환은 루프 안에서.
- 결정 10: 루프 쪽 재시도는 두지 않는다(02 재시도 한 층 유지).
- 루프 반복 상한(Prospero `turn_budget` 0·`task_budget` 200, Claude Code `--max-turns`, OpenCode `steps: 8`, Pi `AgentState.maxTurns` 도달 시 `turn_limit`, Codex는 상한 키 없음): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-2 루프 반복 상한' 절.
- 제약 디코딩(llguidance MIT 1.9.1, 50μs/token, 생성 시작 비용 거의 없음): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-2·03-4 도구 호출 형식과 제약 생성' 절.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 루프 골격·1안 경로 | 시스템 프롬프트 조립, 메시지 기록, 1안 왕복, 반복 상한·종료 | 2안 본문, 도구 본문 | 루프 모듈 + 모의 서버 시험 | cargo fmt/clippy/test | 03-1 |
| T2 폴백 연결 지점 | 미지원 감지 인터페이스·4xx 판별·전환 후보 기록 자리 | 2안 조립 본문 | 감지 타입 + 시험 | cargo fmt/clippy/test | T1 |
| T3 구조 점검 (미커밋 작업 파일 전수) | 03-2가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1·T2 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/02-agent-loop/T1-agent-loop.md` | 루프 골격·1안 경로 | 완료 (r2 PASS) |
| `docs/tasks/03/02-agent-loop/T2-fallback-point.md` | 폴백 연결 지점 | 완료 (r3 PASS) |
| `docs/tasks/03/02-agent-loop/T3-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 완료 (표 32종·잔여 1건 이관) |
| `docs/tasks/03/02-agent-loop/T4-residual-fix.md` | 잔여 R1 보정(책임 분리·책임용 시험) | 완료 (r1 미달 major 2·minor 4 → 보정 → r2 미달 minor 1 → 근거 보정·코드 확정) |

## AC

1. 모의 서버 시나리오에서 도구 호출 → 결과 전달 → 최종 답 루프가 끝까지 돈다(AC 1 계승).
2. 4xx로 도구 미지원이 감지되면 이유가 담긴 오류를 낸다.
3. 인자 JSON이 깨지면 복구를 시도하고, 실패하면 짧은 오류를 모델에 돌려준다.
4. 기본 온도는 0이다.
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 리스크

- 도구 호출 없이 일반 텍스트만 오는 경우의 최종 답 판별은 스모크(03-10)에서 확정한다(연구 기록의 미적용 항목).

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
