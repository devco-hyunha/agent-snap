# 09 판정 모델 통합과 평가

- 상태: 계획

시작 전 확인: 판정 모델의 권한 범위를 사용자에게 다시 확인한다.

## 근거(선행 계획 잔여)
- 07 `tasks.md`의 dev/test 라벨 집약, 08 `tasks.md`의 승인 목록 잔여를 포인터로 따라간다. 07·08 잔여 PASS 뒤에 착수한다.
- 05 산출물 계승: `Monitor` 트레이트에 판정 모델 구현을 얹는다. 수용 지점 상세는 `crates/snap-core/src/monitor/trait.rs`(`Monitor` 문서 주석과 `on_chunk`·`on_step` 메서드 주석). 들어올 자리는 `crates/snap-core/src/monitor/mod.rs`의 `mod` 선언·재수출 한 줄. 등록 경로는 `task.rs` `MonitorWire::spawn`(감시 태스크), `composite.rs` `CompositeMonitor::push`(감시 조합 합성), `correction/wiring.rs` `CorrectionWiring::new`(프로덕션 배선, 프로덕션 조립은 `crates/snap-cli` `chat_turn` 훅 경로). 다단계 구조(규칙 → 소형 CPU 모델 → 필요할 때만 큰 판정, arXiv 2512.19011)는 `Monitor` 트레이트가 구현체 내부 단계로 받음. 02가 넘긴 요청 단위 시각·사용량을 판정 지연·지표로 쓴다.
- 07이 넘긴 dev 세션 출력을 평가 재료로 쓰고, test 분할은 이 계획이 읽지 않는다.

## 목적
승인된 후보를 `Monitor` 구현으로 에이전트에 얹고, 작업 07의 dev 세션 출력으로 평가해 선정한다.

## 범위(In)
- 교정 판단은 판정 모델이 한다. 별도 교정 모델은 두지 않는다. 교정은 사람 검토 없이 자동으로 하고, 감시·교정 대상은 대화 응답과 에이전트가 쓰는 문서 전체다.
- 승인 목록만 `models/`(git 제외)에 받는다. 실행은 CPU로 고정한다.
- 후보마다 먼저 알려진 예시 몇 개로 호출 방식이 맞는지 확인한 뒤 본 평가를 한다.
- 생성형 판정기의 질문 문장은 dev에서만 고르고 고정한다.
- `snap judge-eval`: 저장된 세션 청크를 재생해 판정을 흉내 낸다.
- 보고서 `.local/reports/09-judge.md`: 범주별 정밀도, 재현율, 오탐률, 감지 지연, CPU p50/p95, 최대 메모리. 말만 바꾼 반복은 따로 낸다. 규칙 감시기와 비교한다.

## 반영할 연구
- 판정기는 자기 일관성이 아니라 독립 라벨과의 일치로만 평가한다(2609.13824).

## AC
1. 후보와 규칙 기준선의 지표 표가 있고, GPU를 쓰지 않았음을 로그로 보인다.
2. 선정안의 dev 결과를 잠정 목표 대비로 적는다. 미달이면 미달로 보고하고 목표를 낮추지 않는다.
3. 선정 모델이 에이전트에 통합되어 설정으로 켜고 끌 수 있다.
4. test 분할을 읽으려 하면 오류가 난다(테스트).
5. RESEARCH.md에 조사 항목과 적용 위치가 있다. 검증 명령(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`)을 통과한다.
6. 교정 판단은 판정 모델이 하고 별도 교정 모델은 없다. 교정은 사람 검토 없이 자동으로 일어나며, 감시·교정 대상에 대화 응답과 에이전트가 쓰는 문서 전체가 포함된다(테스트).

## 리스크
모델이 규칙보다 못하면 결과를 그대로 보고하고, 모델을 뺄지는 사용자에게 묻는다(제품 결과 변경).

## DoD
AC 충족, 검증 통과, 리뷰 PASS.
- 공통 기준: 세부 작업은 지정 잎 11종(solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale)을 따르고, 마지막 단계로 구조 점검 표를 남기며, Windows 로컬·WSL(Ubuntu) 게이트 3종 동등 검증을 같은 커밋에서 한다.
- 인계: 09 잔여는 `tasks.md`의 `## 잔여` 절에 남긴다. 10에 넘길 선정안 지표 집약과 규칙 기준선 비교표를 10 계획 근거 절이 가리키게 한다.