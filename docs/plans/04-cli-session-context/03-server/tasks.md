# 04-3 서버 층 작업 계획

- 상태: 완료 (2026-12-13 사용자 승인. T1~T6 구현·독립 리뷰 PASS·구조 점검 표 산출물 완료, 게이트(Windows·WSL) 통과)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절. 이 문서에는 표를 다시 쓰지 않는다.

## 단계

### T1 서버 설정과 진입
- 근거: 결정 2(수신 주소는 `snap.jsonc`), 상위 기획 04-3 항목.
- 범위: `snap.jsonc`에 서버 수신 주소·포트·외부 바인딩 켜기 설정 추가, `snap-cli` 서버 진입.
- 금지: 로직 복사(03·04 모듈 재사용만), 키 값 설정 파일 저장, 코드 하드코딩 주소.
- 확인: 설정으로 주소·포트가 정해짐, 외부 바인딩은 설정으로 켤 때만 허용.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/03-server/T1-server-config.md` 라운드 보고

### T2 인증
- 근거: 결정 75(토큰 인증), 결정 23(만료=거부 계승 재료).
- 범위: `Authorization: Bearer` 토큰 인증. 루프백도 항상 인증, 외부 바인딩은 설정으로 켤 때만+토큰 강제. 토큰은 자격 파일·환경 변수.
- 금지: HTTP Basic, 키 값 로그 출력, 코드 하드코딩 주소.
- 확인: 토큰 일치·불일치, 루프백도 인증 거침, 외부 바인딩 토큰 강제.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/03-server/T2-auth.md` 라운드 보고

### T3 세션 이어가기 라우트
- 근거: 상위 기획 04-3, 결정 69(지목·접근 범위 계승).
- 범위: 세션 지목·이어 가기를 일반 HTTP(`GET`/`POST`)로 노출. 04-1 `session/` 재사용.
- 금지: 세션 로직 복사, 압축(04-2 범위), 슬래시 커맨드(04-4).
- 확인: 지목·이어 가기 왕복, 접근 범위 거부.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/03-server/T3-session-routes.md` 라운드 보고

### T4 스트리밍 표시 SSE
- 근거: 결정 77(SSE), 결정 35(델타 한곳 계승).
- 범위: 응답 스트림을 SSE로 노출. 02 델타·04-1 표시 재료 재사용.
- 금지: 양방향 명령(웹소켓), 상태 라인(04-4).
- 확인: 델타 표시, 연결 종료, 재연결.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/03-server/T4-stream-sse.md` 라운드 보고

### T5 승인 요청 외부화
- 근거: 결정 77(POST 결정 + SSE 대기 통보), 결정 23(만료=거부).
- 범위: 승인 요청을 `POST` 결정 + SSE 대기 통보로 노출. `Approver` 서버 구현체로 대기·거부·만료 반환.
- 금지: 승인 로직 복사, 승인 규칙 테이블(03-10), 웹소켓.
- 확인: `POST` 결정, 대기 통보, 만료=거부, 승인자 미주입 거부.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/03-server/T5-approval.md` 라운드 보고

### T6 구조 점검 (마지막)
- 범위: 커밋되지 않은 모든 작업 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 하위 책임 나열과 분리 판단을 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 기능 단위 통과로 갈음 금지. 대상 스코어 축소 금지(`git status`와 미추적 파일까지 포함해 참값을 정한다).
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`) 이상, 코드 줄이 바뀌면 게이트 3종.
- 산출물: `docs/tasks/04/03-server/T6-structure-check.md`의 구조 점검 표

## 잔여

- (해소됨 2026-12-13) T6 구조 점검 위반 1번(가드 경유 중복): 호출부를 `session::guard` 직접 호출로 바꾸고 forwarding 파일 2종을 휴지통으로 정리했다. 기록: `T6-structure-check.md` 위반 절 해소 항목, 위임 `.local/briefs/04-3-guard-fix-1.md`.
- (해소됨 2026-12-14) 리스너 점화·Axum 배선 인계: 이 문서 T1·T3·T4가 "신호 변환 층만"으로 넘긴 리스너 점화와 라우트 배선을 유지보수 계획 `docs/plans/maintenance/04-leak-fix/plan.md`가 흡수했다. `snap-cli` 진입(`server_ignite.rs`·`server_run.rs`)에서 `ServerSettings`로 리스너를 켜고 라우트 5종이 뜨게 배선 완료. `rotate_token`·`tls_dir`도 제품 호출부에서 설정 그대로 넘김.

## 테스트 계획

가짜 승인자와 모의 서버를 주입하고 네트워크 없이 확인한다.

## DoD

- 상위 기획 AC 중 04-3 범위(서버 주소·포트 설정, 루프백 기본, 외부 접속 인증)를 충족한다.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- `docs/reviews/04/`에 리뷰 PASS 기록이 있다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.