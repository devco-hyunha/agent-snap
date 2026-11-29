# 03-2 작업 계획

- 상태: 계획 (착수 승인 대기)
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
- 범위: 03-2가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
02가 만든 모의 서버 재료를 재사용해 네트워크 없이 확인한다. 실제 엔드포인트 확인은 03-10 스모크로 미룬다.

## DoD
AC 1~5 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.