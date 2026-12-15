# 03-4 호출 형식 2안 텍스트 프로토콜 폴백: 상세 기획

- 상태: 완료 (착수 승인 완료 2026-12-01. T1 구현 완료·리뷰 r1~r5 닫음(기록 `docs/reviews/03/03-4-t1-r1-r5.md`). T2 구조 점검 완료(표 143종, 리뷰 r1 major 5·r2 minor 4·r3 major 1·minor 3·r4 minor 1 전부 해소 — 기록 `docs/reviews/03/03-4-t2-r1.md`·`03-4-t2-r2.md`·`03-4-t2-r3.md`). 잔여 R1~R7 SRP·타입 정의 분리·폴더링 21건 해소. 게이트 4종 Windows·WSL 통과, 시험 601. 2안 결과는 `role: user` 글자라 호출 id 매김 불필요, 1안 id 재투입 함정은 07 실측 이관(번호 재조정 2026-12-15: 기존 06→07). PR #22로 `feature/agent` 병합 완료(2026-12-01))
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-2](../02-agent-loop/plan.md)

## 목적

도구 호출을 지원하지 않는 로컬 모델에서 텍스트 프로토콜(2안)로 폴백하는 경로를 만든다. 03-2 루프 안에서 형식을 고르고, 1안에서 2안으로 전환한다.

## 범위(In)

- 2안 조립: `tools` 배열을 빼고, 프롬프트에 스키마를 적고 JSON·태그로 쓰게 한 뒤 응답 글자에서 호출을 뽑는다.
- 전환 규칙: 선언(`tool_call_form` `openai`·`text`·`auto`) 우선, `auto`일 때만 4x 상태 코드 표로 감지. 텍스트 2회 연속에서 전환.
- 복원 래더: Markdown 코드블럭 둘레 제거 → 중괄호 객체 추출 → 파싱 → 닫힘 기호 1회 복구 → `Tool::schema` 검증 → 모호하면 거부하고 짧은 오류.
- 이어쓰기: 1안에서 쌓은 messages를 두고 2안 줄만 새로 붙임. 2안 assistant는 `tool_calls` 없이 내용만, 도구 결과는 `role: user` 글자로 붙임.
- 설정 칸 `tool_call_form`(`openai` 기본·`text`·`auto`)을 `ModelConfig`에 더하고 읽기·저장·기본값·예시 파일을 같은 작업에서 고친다.

## 비범위(Out)

- 1안 본문: 03-2.
- 다중 호출(2개 이상) 파싱: 07 실측 후.
- 스키마 압축(TSCG·TOON): 07 후보.

## 설계 근거

- 결정 25의 2안 전환 설계 8결정. 상세: [research/03-tool-calling-forms.md](../../../research/03-tool-calling-forms.md) 7·8절.
- arXiv 2609.07370 파서 권고(복원 래더 ①~⑤와 같은 순서).
- 본문 글자·`type` 판별 금지(서버마다 코드·`type` 불일치).
- 제약 디코딩(llguidance MIT 1.9.1, 50μs/token, 생성 시작 비용 거의 없음. xgrammar은 사전 계산 지연으로 기각): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-2·03-4 도구 호출 형식과 제약 생성' 절.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 2안 폴백 경로 | 2안 조립·복원 래더·전환 규칙·`tool_call_form` 설정 칸 | 1안 재작성, 다중 호출 | 폴백 모듈 + 설정 읽기/저장 + 시험 | cargo fmt/clippy/test | 03-2 |
| T2 구조 점검 (미커밋 작업 파일 전수) | 03-4가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/04-form-protocol/T1-text-protocol-fallback.md` | 2안 폴백 경로 | 완료 (r5 보정 해소로 닫음) |
| `docs/tasks/03/04-form-protocol/T2-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 완료 |

## AC

1. `tool_call_form`이 `text`면 2안으로 조립하고, `auto`는 4x 감지로 전환한다.
2. 텍스트 1회 응답은 정상 종료하고 전환 후보만 기록한다. 전환 확정은 2회 연속에서 한다.
3. 복원 래더가 순서대로 동작하고, 모호하면 거부하고 짧은 오류를 낸다.
4. `tool_call_form` 설정 칸 읽기·저장·기본값이 결정 20 규칙과 같은 자리에서 동작한다.
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 리스크

- `tool_call_id` 재투입 400 함정(9자리 충돌)은 구현에서 id 생성 규칙을 정하고 07(실사용 데이터 수집)에서 실측한다.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
