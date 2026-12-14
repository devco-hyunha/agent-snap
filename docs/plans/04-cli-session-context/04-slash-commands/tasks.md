# 04-4 슬래시 커맨드·상태 라인 작업 계획

- 상태: 점검 항목 표·작업계획 표·작업 파일 표·tasks 단계 채움. 승인 완료(2026-12-13, 브랜치 `feature/session-commands`). T1 완료(독립 리뷰 PASS). T2 완료(리뷰 지적 4건·재리뷰 지적 2건 보정 후 PASS). T3 완료(독립 리뷰 PASS). T4 완료(독립 리뷰 PASS). T5 완료(독립 리뷰 PASS, 코드 변경 0건). T6 완료(구조 점검 표 산출물, 위반 6건 분리 보정 후 해소). 커밋 직전 검증 완료(게이트 4종·WSL 게이트 3종, 커밋 허락 2026-12-14). 완료(2026-12-14): CI 게이트 2종(ubuntu·windows) 통과, PR #39로 `feature/session` 병합.
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절. 이 문서에는 표를 다시 쓰지 않는다.

## 단계

(슬래시 커맨드·상태 라인·출력 형식 단계는 04-4 착수 시 확정한다. 착수 시점에 단계 표를 채운다.)

### T1 슬래시 커맨드 체계와 큐 처리
- 근거: 리서치 질문 1(관행: 시작 인식·큐잉·조회성 즉시·해석/표시 분리), 04-4 `plan.md` 범위 절.
- 범위: 메시지 시작에서만 인식+인수, `/help` 목록, 에러 3종(오타·미제공·실행 실패), 응답 중 큐잉 기본+조회성 명령만 즉시, 기존 `/models`·`/sessions`·`/session` 통합, 해석과 표시 파일 분리, 문구 locale 키.
- 금지: 상태 라인, `/compact` 실행(04-4 T2), 서버 노출, 커맨드 정의 파일(사용자 확장).
- 확인: 명령 해석과 표시가 파일로 나뉨, 큐잉 동작이 시험으로 확인됨, 문구가 전부 locale 키로 나왔음.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/04-slash-commands/T1-command-system.md` 라운드 보고

### T2 /compact 연결
- 근거: 04-2 `tasks.md` `## 잔여` 절(프로덕션 연결 지점), 결정 71(압축 알림·제약 레지스트리), 결정 30(어림 가리기).
- 범위: `/compact` 실행 시 `compact_pipeline` 호출→`MessageRecord::replace`로 전송 맥락 교체, 압축 이벤트 알림, 재주입 판정을 호출 전에 평가+압축 후 재주입, 압축 입력 1차 가리기(`RecordRedactor` 주입).
- 금지: 압축 파이프라인 로직 재구현(04-2 모듈 재사용만), 서버 노출, 원본 세션 기록 삭제.
- 확인: 압축 후에도 현재 지시·미완 작업이 보존됨, 재주입이 지시 파일 소거를 막음, 압축 입력에 평문이 남지 않음.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/04-slash-commands/T2-compact-connect.md` 라운드 보고

### T3 임계치 설정과 상태 라인
- 근거: 결정 79(압축 임계치, 정본 `docs/decisions/D79-context-compact-threshold.md`), 결정 20(`context_window`), 리서치 질문 2(상태 라인 관행).
- 범위: 퍼센트(1~90, 초과분 90 강제)+토큰 수치 설정 키, 더 이른 값(OR) 기준 미리 압축 판정, 상태 라인(모델 이름+사용률 %, 분모 `context_window`, 임계 경고 표시, 값 없으면 숨김, 턴 단위 갱신), 상수·locale 자리.
- 금지: 스트림 중 실시간 갱신, 표시 항목 켜고 끄기 설정, 제품 임계 기본값 수치 임의 변경.
- 확인: 창을 넘기 전에 임계치에서 압축이 시작됨, 90 초과 퍼센트는 90으로 강제됨, 상태 라인이 턴 단위로 갱신됨.
- 검증: 게이트 3종(양쪽 OS). 모의 서버로 임계치 동작을 확인.
- 산출물: `docs/tasks/04/04-slash-commands/T3-threshold-statusline.md` 라운드 보고

### T4 지시 색인 연결과 지시 최상위 확인
- 근거: 04-2 `tasks.md` `## 잔여` 절(요청 경계 감지·2층 토글), 04-1 `tasks.md` T4 절(사용자 지시 최상위 이관), 상위 기획 "요청 앞 고정".
- 범위: 요청 경계에서 `scan_instructions`+`detect_changes` 호출, 바뀐 파일만 재읽기, 지시 주입은 요청 앞 고정, 2층 토글(`resolve_toggle` 호출부+표시), 사용자 지시 최상위 배치 확인.
- 금지: 지시 파일 감지 방법 변경(git 사용 금지), 규칙 감시(05), 메모리 계층 확장(04-2).
- 확인: 파일 변경이 다음 요청 경계에서 반영됨, 읽기 실패 시 마지막 정상본 보존, 사용자 지시가 최상위로 성립함을 확인.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/04-slash-commands/T4-instruction-connect.md` 라운드 보고

### T5 출력 형식 정리
- 근거: 04-4 `plan.md` 범위 절(출력 형식), 상수·텍스트 배치 규칙.
- 범위: 대화형 출력 표시 형식 정리(reasoning 구분·도구 표시·압축·교체 알림 표시), 문구 전부 locale 키, 함수 내 즉석 문자열 제거.
- 금지: 새 표시 항목 추가, 상태 라인 재구성(T3).
- 확인: 문구가 전부 locale 키로 나왔음, 즉석 문자열이 없음.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/04-slash-commands/T5-output-format.md` 라운드 보고

### T6 구조 점검 (마지막)
- 범위: 커밋되지 않은 모든 작업 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 하위 책임 나열과 분리 판단을 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 기능 단위 통과로 갈음 금지. 대상 스코어 축소 금지.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용이면 경량 게이트, 코드 줄이 바뀌면 게이트 3종.
- 산출물: `docs/tasks/04/04-slash-commands/T6-structure-check.md`의 구조 점검 표

## 잔여

없음. 커밋 직전 단위도 완료했다: 게이트 4종(`cargo deny check` 포함)과 WSL Ubuntu 게이트 3종 전부 종료 코드 0, 커밋 허락을 받았다(2026-12-14). 로그: `.local/logs/04-4-slash-commands/commit-gate-*.log`.

## 테스트 계획

가짜 승인자와 모의 서버를 주입하고 네트워크 없이 확인한다.

## DoD

- 상위 기획 AC 중 04-4 범위(슬래시 커맨드·상태 라인·출력 형식)를 충족한다.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- `docs/reviews/04/`에 리뷰 PASS 기록이 있다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.