# 06 유지보수(`stability-fix`): 작업 목록

- 상태: 완료 (2026-12-28 T1~T5·T-FIN 전체 완료, 독립 리뷰 PASS)
- 상위: [plan.md](plan.md)
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.

## T1: 문서 정합 및 로드맵 현행화

- 근거: `plan.md` 범위 1번, 결정 94·95·108, 2026-12-28 사용자 방향 확정(4단계는 07 이전).
- 범위: `PLAN.md`·`06-ui.md`·`04-side-panel/plan.md`·`DECISIONS.md`·`05-voice/plan.md`·`06-integration/plan.md`·`PROJECT_RULES.md` 갱신.
- 금지: 코드 수정, `.cursor/` `.gitignore` 변경.
- 확인: 7개 문서에 구버전 Dioxus 경로·브랜치/병합 대기 문구·D108 누락이 없고, `06-ui.md`에 `## AC` 절과 4단계(07 이전) 로드맵이 반영되었다.
- 검증: 문서 연쇄 대조 및 독립 문서 리뷰 PASS.

## T2: 서버 라우터 SRP 분리·승인 이벤트 보정·CORS 허용 목록

- 근거: `plan.md` 범위 2번, `PROJECT_RULES.md` 개발 규칙(100줄 트리거·타입 분리).
- 범위: `crates/snap-core/src/server/listener/routes.rs`를 `routes/` 하위 모듈(`mod.rs`·`state.rs`·`cors.rs`·도메인 핸들러)로 분리, `decision_handler`/`session_approval_handler` 성공(200) 조건 추가, CORS 허용 출처 제한, 단위 시험 추가.
- 금지: 기존 라우트 경로·JSON 응답 스키마 변경, 테스트 밖 `unwrap`/`expect`.
- 확인: `AppState`와 핸들러가 분리되고, 실패 응답 시 라이브 이벤트가 쌓이지 않으며, 임의 외부 Origin이 반사되지 않는다.
- 검증: Windows·WSL 게이트 3종 통과 및 독립 리뷰 PASS.

## T3: 프론트 결함 3건 수정 및 로케일 정리

- 근거: `plan.md` 범위 3번, `constants-locale.md`.
- 범위: `chat-view.tsx` 자동 스크롤 의존성 수정, `app.tsx` `reconnectStream` `appliedRowCount` 초기화 및 `onSearch` 대상 수정, `convert.ts`·`app.tsx`·`terminal-view.tsx` 하드코딩 문구의 `locale/ko`·`locale/en` 이관, 단위 시험.
- 금지: 2단계 리치 UI 기능 선구현.
- 확인: 새 델타 도착 시 자동 스크롤이 동작하고, 재연결 후 이벤트 누락이 없으며, 검색 단축키가 검색창에 포커스하고, 대상 파일 3곳에 하드코딩 표시 문구가 없다.
- 검증: `pnpm exec tsc --noEmit`, `pnpm lint`, UI 단위 테스트 통과 및 독립 리뷰 PASS.

## T4: 06-3 T11 승인 카드 포커스 트랩 및 `kind` 분기

- 근거: `plan.md` 범위 4번, `03-dioxus-client/tasks.md` T11 잔여, 결정 97·105.
- 범위: `approval-card.tsx` 마운트 자동 포커스·`Tab`/`Shift+Tab` 포커스 트랩·`kind` 분기 표시 구현 및 단위 시험.
- 금지: snap에 없는 가짜 kind 생성, 승인 모델 변경.
- 확인: 마운트 시 포커스가 카드에 잡히고 `Tab`/`Shift+Tab`이 순환하며 `Esc`가 거부로 회신되고 `kind`별 라벨/설명이 분기된다.
- 검증: `pnpm exec tsc --noEmit`, `pnpm lint`, UI 단위 테스트 통과 및 독립 리뷰 PASS.

## T5: 미실행 브라우저 시나리오 및 전체 게이트 검증

- 근거: `plan.md` 범위 5번, `browser-test.md` 미실행 목록.
- 범위: C3·C4·D3·D4·D5·E3·F1·F2 시나리오 실측 및 `browser-test.md` 결과 기록, Windows·WSL 게이트 3종 및 프론트 게이트 전체 검증.
- 금지: 실패 항목 임의 생략·거짓 통과 기록.
- 확인: 미실행 8건의 실행 결과가 `browser-test.md`에 기록되고, 양쪽 OS 게이트와 프론트 게이트가 종료 코드 0으로 통과한다.
- 검증: 게이트 로그 및 브라우저 재검증 기록, 독립 리뷰 PASS.

## T-FIN: 구조 점검

- 범위: `git status`와 미추적 파일 기준 커밋되지 않은 모든 작업 파일을 `PROJECT_RULES.md` 개발 규칙에 견줘 전수 표로 작성한다.
- 금지: 대상 파일 축소, 표 미작성 판정.
- 확인: `docs/tasks/06/stability-fix/T-FIN-structure-check.md`에 대상 파일 전수 표가 채워지고 위반 0건이다.

## 테스트 계획

- Rust 단위/통합: CORS 허용/차단 출처, 승인 결정 실패(401/400/409) 시 `LiveBoard` 미발행, 분리된 라우터 전체 기존 시험 회귀.
- 프론트 단위: 자동 스크롤 행 증가 반응, `onSearch` 포커스 대상, 스트림 로케일 변환, 승인 카드 포커스 트랩·Esc·kind 분기.
- 브라우저 E2E: `browser-test.md` 미실행 8건 실동작 확인.

## 잔여

- `docs/plans/06-ui/browser-test.md`의 실브라우저 LLM 대면 시나리오 8건(C3·C4·D3·D4·D5·E3·F1·F2): 자동 단위·통합 시험은 전수 통과했으나 실서버·LLM 대면 조작은 미실행이므로 다음 실기동 시점(2단계 `06-rich-ux` 또는 `06-6` 통합 검증)에 함께 확인한다.

## DoD

- T1~T5·T-FIN 전체 완료 및 독립 리뷰 PASS.
- Windows·WSL 게이트 3종과 프론트 게이트 통과.
- `plan.md` AC 1~6 전부 충족.
