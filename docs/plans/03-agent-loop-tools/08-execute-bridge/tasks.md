# 03-8 작업 계획

- 상태: 완료 (착수 승인 2026-12-04. 결정 47·48·49 반영. `parallel` 워커 스레드 구조로 r3·r4 구현, Windows·WSL 게이트 3종 통과. 독립 리뷰 r1 미달→지적 해소→r2 새 지적 3건→r3 PASS, 리뷰 기록 `docs/reviews/03/03-8-t2-r1-r3.md`. T3 구조 점검 표 산출→T4 잔여 R1~R6 해소 (R5 r1 정합 3건 Fast-track 해소). 작업 단위 종합 리뷰 PASS `docs/reviews/03/03-8-unit-r1.md`, 게이트 4종 Windows·WSL 통과. `feature/agent` 병합 완료 (2026-12-06). 잔여(승인 결합·`Tool::execute` async화)는 03-13의 T0으로 편입(결정 66))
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
- 범위: `rquickjs` 왕복(`parallel` 켜고 `thread::scope` 워커 스레드, 결정 49), 읽기 전용 도구 4종 등록, 허용 도구 밖 호출 거부, 스크립트 한도 상수 배치(메모리 128MiB·스택 256x1024), `agent.script_timeout_seconds` 설정 읽기·기본값·예시 파일, 호출 기록 연결.
- 승인 게이트 결합은 결정 48로 1차 봉인(잔여). 허용 도구 4종은 `executes_writes()`가 false라 승인 게이트를 거치지 않음.
- 금지: 쓰기·편집·명령 개방, 다중 호출 조합.
- 확인: 조합 호출, 허용 밖 거부, 한도 초과 정지, 호출 기록 `[execute][i/total]` 요청 기록 표시, 결과 1개만 수확, 설정 키 0·음수 거부.
- 검증: 게이트 3종 (Windows·WSL).

### T3 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-8이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
네트워크 없이 스크립트 문자열로 확인한다. 엔진 기동 시간·바이너리 크기는 스모크(03-13)에서 실측해 기록한다.

## DoD
AC 1~8 충족(spec.md 정본, 결정 47·48 반영으로 승인 결합 AC는 잔여 이관), 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.