# 05-5 작업 계획 (판정 모델 수용용 인터페이스 문서화)

- 상태: 계획
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.agents/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.

## 단계

### T1 판정 모델 수용 지점 문서화
- 근거: 상위 05 계획 AC 4, 리서치 2512.19011(다단계 구조).
- 범위: `Monitor` 트레이트 주석에 판정 모델이 채우는 지점, 입력·출력, 확장 지점·등록 방법, 다단계 구조 반영 문서화.
- 금지: 코드 동작 변경, 함수 내 즉석 문자열.
- 확인: 판정 모델이 같은 트레이트로 들어올 수 있음을 주석이 밝힘, 확장 지점이 문서로 남음.
- 검증: 게이트 3종(양쪽 OS). 주석 전용이면 경량 게이트.
- 산출물: `docs/tasks/05/04-judge-interface/T1-judge-interface.md` 라운드 보고

### T-FIN 구조 점검 (마지막)
- 근거: PROJECT_RULES 개발 규칙, 상위 05 계획 "세부 작업 공통 기준".
- 범위: 커밋되지 않은 모든 작업 파일을 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 대상 스코어 축소 금지.
- 확인: 위반 0건 또는 잔여를 `## 잔여` 절에 이관.
- 검증: 주석 전용이면 경량 게이트, 코드 줄이 바뀌면 게이트 3종.
- 산출물: `docs/tasks/05/04-judge-interface/T-FIN-structure-check.md` 구조 점검 표

## 잔여

(착수 후 작성.)

## 테스트 계획

- 문서 주석 확인(코드 리뷰).
- `cargo doc` 경고 없음 확인.

## DoD

- 상위 05 계획 AC 4를 이 세부 범위에서 충족한다.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.