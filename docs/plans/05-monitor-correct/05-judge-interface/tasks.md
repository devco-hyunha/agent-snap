# 05-5 작업 계획 (판정 모델 수용용 인터페이스 문서화)

- 상태: 완료 (T1·T-FIN 완료, 독립 리뷰·구조 점검 반영 완료. PR #48로 `feature/monitor` 병합, 2026-12-20)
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
- 산출물: `docs/tasks/05/05-judge-interface/T1-judge-interface.md` 라운드 보고

### T-FIN 구조 점검 (마지막)
- 근거: PROJECT_RULES 개발 규칙, 상위 05 계획 "세부 작업 공통 기준".
- 범위: 커밋되지 않은 모든 작업 파일을 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 대상 스코어 축소 금지.
- 확인: 위반 0건 또는 잔여를 `## 잔여` 절에 이관.
- 검증: 주석 전용이면 경량 게이트, 코드 줄이 바뀌면 게이트 3종.
- 산출물: `docs/tasks/05/05-judge-interface/T-FIN-structure-check.md` 구조 점검 표

## 잔여

(04 구조 점검 지적 7건은 이 절에서 해소 확인을 마쳤다. 2026-12-20 독립 리뷰·구조 점검에서 확인.)

1. 등록 방법 문서의 두 번째 항이 실제 코드에 없다(04 T-FIN 지적 1). 해소: 등록 경로 세 종(`MonitorWire::spawn`·`CompositeMonitor::push`·`CorrectionWiring::new`)이 09 계획 근거 절에 정리됨. 05-5 독립 리뷰가 세 경로 실재를 코드로 확인.
2. 09 계획 포인터가 메서드 주석까지 가리키지 않는다(04 T-FIN 지적 2). 해소: 09 근거 절 포인터가 `trait.rs`의 `on_chunk`·`on_step` 메서드 주석까지 가리킴. 독립 리뷰 확인.
3. AC 2 "등록 방법"이 방법 하나만 담았다(04 T-FIN 지적 3). 해소: 1번과 같은 정리로 세 경로를 담음. 독립 리뷰 확인.
4. 상태 줄에 git 상태를 적었다(04 T-FIN 지적 4, major). 해소: 04·05 문서 상태 줄에서 "커밋 대기" 문구를 모두 제거함.
5. 브랜치 이름에 작업 번호가 있다(04 T-FIN 지적 5). 미해결: `feature/monitor-judge-doc`는 번호가 없지만 브랜치를 다시 만들 수 없어 유지. 다음 브랜치부터는 작업 성격을 밝히는 이름만 쓴다.
6. DoD가 이번 검증 기준과 어긋난다(04 T-FIN 지적 6). 해소: 이 파일 DoD에 경량 게이트 갈음 문구를 포함함.
7. 05-4 `tasks.md` `## 잔여` 절이 비어 있다(04 T-FIN 지적 7). 해소: 05-4 `tasks.md` 잔여 절에 05-4 지적을 채움.
8. 커밋된 기존 주석에 명사형 아닌 종결 1건(05-5 주석 리뷰 minor). `monitor/correct/log/outcome.rs` 모듈 주석 둘째 줄 "여기서는 오류→결과 매핑만 둔다". 해소: 같은 계획 안에서 fast-track으로 명사형 종결로 고침("...매핑만 맡음"). 09로 인계하지 않음(잔여는 같은 계획 안에서 잇는 규칙).

## 테스트 계획

- 문서 주석 확인(코드 리뷰).
- `cargo doc` 경고 없음 확인.

## DoD

- 상위 05 계획 AC 4를 이 세부 범위에서 충족한다.
- 주석 전용이면 경량 게이트(`cargo fmt --check`)로 갈음하고, 코드 줄이 바뀌면 게이트 3종으로 승격해 양쪽 OS에서 검증한다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.