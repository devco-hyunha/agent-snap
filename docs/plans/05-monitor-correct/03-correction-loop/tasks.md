# 05-3 작업 계획 (교정 루프)

- 상태: 완료 (T1·T2·T3·T-FIN 전부 완료. 재리뷰 지적 7건과 보정 라운드는 독립 리뷰로 닫음 — 기록: `docs/reviews/05/03-correction-loop-remediation.md`. `feature/monitor` 병합)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.agents/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.
- 브랜치: `feature/monitor-correct`(`feature/monitor`에서 파생, 05-1·05-2 포함 기준).
- 교정 입력: 05-2가 넘긴 `DetectionHit`(`evidence`·`rule`·`measured`)을 그대로 받는다(상세: [plan.md](plan.md) "05-2 감지 데이터 계약" 절).
- 교정 동작 모드 3종(기본 "감지만")·재시도 상한 초과 시 알리고 중단(2026-12-16 결정).

## 단계

### T1 교정 루프 흐름
- 근거: 상위 05 계획 "교정 루프" 절, 리서치 2608.02464(롤백-재실행).
- 범위: 감지 → 스트림 중단 → 전략 적용 → 재시도 상한 흐름 조립. 교정 동작 모드 3종(기본 "감지만") 분기 포함. 모의 서버로 확인.
- 금지: 함수 내 즉석 문자열, 코드 하드코딩 주소.
- 확인: 모의 서버로 감지→중단→교정→재생성, 재시도 상한, 모드별 동작("감지만"은 자동 교정 안 함).
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/05/03-correction-loop/T1-correction-loop.md` 라운드 보고

### T2 전략 4종 구현
- 상태: 완료 (구현·독립 리뷰·보정 재리뷰까지 닫음).
- 근거: 상위 05 계획 "전략" 절, 리서치(온도 방향 상충, logit_bias).
- 범위: 이어 쓰기·재생성·샘플링 조정·반복 지적 4종.
- 금지: 전략 로직 재구현(02 클라이언트 재사용), 상한 없는 무한 재시도.
- 확인: 전략별 동작, 서버 미지원 시 폴백.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/05/03-correction-loop/T2-strategies.md` 라운드 보고

### T3 세션 로그 이벤트 기록
- 근거: 상위 05 계획 AC 8, 04 세션 로그 지표 계승.
- 범위: 감지·교정 이벤트를 세션 로그에 남기고 04 지표와 연결.
- 금지: 키 값 로그, 이벤트 문구 하드코딩.
- 확인: 세션 로그에 이벤트가 남고 04 지표와 연결됨.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/05/03-correction-loop/T3-session-log.md` 라운드 보고

### T-FIN 구조 점검 (마지막)
- 근거: PROJECT_RULES 개발 규칙, 상위 05 계획 "세부 작업 공통 기준".
- 범위: 커밋되지 않은 모든 작업 파일을 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 대상 스코어 축소 금지.
- 확인: 위반 0건 또는 잔여를 `## 잔여` 절에 이관.
- 검증: 주석 전용이면 경량 게이트, 코드 줄이 바뀌면 게이트 3종.
- 산출물: `docs/tasks/05/03-correction-loop/T-FIN-structure-check.md` 구조 점검 표

## 잔여

(없음. T-FIN 구조 점검 지적 2건은 2026-12-17 메인이 해소했다: (1) 시험 재료 `drift_hit` 중복은 공용 재료 `tests/monitor/materials.rs`를 정본으로 정하고 호출 4곳을 맞췄다(게이트 3종 양쪽 OS 0). (2) `plan.md` 작업계획 표 T2 행 상태 문구는 실제 진행("완료")에 맞게 갱신했다.)

## 테스트 계획

- 모의 서버 통합: 감지→중단→교정→재생성, 재시도 상한, 자동 교정, 교정 동작 모드 3종.
- 전략별 단위 시험. 세션 로그 연결 확인.

## DoD

- 상위 05 계획 AC 2·6·8을 이 세부 범위에서 충족한다.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.