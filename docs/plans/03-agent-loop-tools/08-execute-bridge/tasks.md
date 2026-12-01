# 03-8 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 엔진 선택 확정
- 근거: 연구 기록 '03-8 rquickjs 실행 한도' 절.
- 범위: `rquickjs` 최신 버전·라이선스·MSRV·기능 확인(결정 26 기준 재확인).
- 금지: 코드 도입.
- 확인: crates.io·docs.rs 확인 결과를 엔진 선택 메모에 남긴다.
- 검증: crates.io·docs.rs 열람 기록.

### T2 execute 브리지
- 범위: `rquickjs` 왕복, 읽기 전용 도구 4종 등록, 승인 게이트 결합, 허용 도구 밖 호출 거부.
- 금지: 쓰기·편집·명령 개방, 다중 호출 조합.
- 확인: 조합 호출, 게이트 대기, 반복문 내 게이트.
- 검증: 게이트 3종.

### T3 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-8이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
네트워크 없이 스크립트 문자열로 확인한다. 엔진 기동 시간·바이너리 크기는 스모크(03-10)에서 실측해 기록한다.

## DoD
AC 1~5 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.