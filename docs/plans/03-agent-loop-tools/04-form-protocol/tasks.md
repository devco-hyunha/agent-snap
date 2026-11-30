# 03-4 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 2안 폴백 경로
- 근거: 연구 기록 '03-2·03-4 도구 호출 형식과 제약 생성' 절.
- 범위: 2안 조립, 복원 래더 6단계, 전환 규칙(선언 우선·`auto` 감지·2회 연속), `tool_call_form` 설정 칸(읽기·저장·기본값·예시 파일).
- 금지: 1안 재작성, 다중 호출 파싱, 스키마 압축.
- 확인: 래더 단계별 동작, 전환 판별, 설정 칸 왕복.
- 검증: 게이트 3종.

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-4가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/04-form-protocol/T2-structure-check.md`의 구조 점검 표

## 테스트 계획
모의 서버 재료로 네트워크 없이 확인한다. `tool_call_id` 재투입 함정은 06 실측 전까지 기록만 남긴다.

## DoD
AC 1~5 충족, 게이트 3종 통과, `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료. Windows·Linux 동등 확인.
