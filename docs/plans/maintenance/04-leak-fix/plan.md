# 04 누락 정리: 리스너 점화·대화형 루프 연결부

- 상태: 완료 (2026-12-14 독립 리뷰 3라운드 후 PASS(기록 `docs/reviews/04/04-leak-unit.md`), Windows·WSL 각 1회 게이트 통과(로그 `.local/logs/04-leak/`). 커밋 2개로 완료: 누락 정리(1997caf)+구조 점검 보정 9건(f11f504, 보정분 독립 리뷰 PASS·검증 fmt·clippy·test 통과, 산출물 `.local/research/04-leak-structure-check.md` 4-1 절))
- 상위 문서: [../../../plans/04-cli-session-context.md](../../../plans/04-cli-session-context.md), 누락 확인 브랜치 `feature/session-leak-check`
- 브랜치: 이 브랜치에서 함께 처리(사용자 결정 2026-12-14)

## 목적

04 플랜 점검에서 확인된 누락 2건을 처리한다.
1. 리스너 점화·Axum 배선: 04-3이 "신호 변환 층만"으로 범위를 좁히며 다음 작업으로 넘긴 리스너를 실제로 켠다.
2. 대화형 루프 연결부: 04-1~04-4가 만든 표시·판정 재료(큐·상태 라인·임계·지시 갱신)를 사용자 입력 루프에 연결한다.

## 근거(선행 계획 잔여)

- 04-3 `tasks.md` T1·T3·T4 기록: "리스너 점화·Axum 배선은 메인 지시: 신호 변환 층만". 이 잔여가 계획 문서 어디에도 인계되지 않은 것이 이번 정리 대상.
- 04-1~04-4 `tasks.md`: 표시·판정 재료는 구현·시험 완료. 제품 루프 연결부가 없음.

## 범위(In)

- 리스너 점화: `snap-cli`의 `server` 진입에서 `snap-core` 서버 모듈을 부르고, 설정(`ServerSettings`)의 수신 주소·포트·외부 바인딩으로 리스너를 연다.
- Axum 배선: 라우트 함수(`session_route`·`continue_route`·`stream_route`·`waiting_route`·`decision_route`)를 Axum 라우터에 배선한다. 신호 변환 로직은 복사하지 않는다.
- 대화형 루프 연결부: `chat` 재료를 쓰는 제품 루프를 만든다. 사용자 입력 → 커맨드 판정(큐·조회성 즉시) → 루프 호출 → 스트림 표시 → 상태 라인 → 턴 지표 기록의 순환을 잇는다.
- 상수·문구: 새 문구는 `locale/`, 상수는 `consts/`에 모은다.
- 토큰 수명(결정 75): 루프백도 항상 토큰 인증. 방식은 둘 다 — 기본은 고정 토큰 수동 교체, 설정으로 시작마다 재발급을 켤 수 있다. 토큰을 바꾸면 전 세션 무효화. 외부 바인딩은 토큰 없으면 거부.
- TLS(결정 76): 외부 바인딩 시 mkcert식 로컬 CA로 자체 서명 발급(경고 없는 HTTPS). 로컬 CA는 접속 기기에서 1회 설치. 외부 도메인 접속은 사용자가 리버스 프록시+Let's Encrypt를 세우고, snap은 프록시 뒤 평문으로 대기(프록시 분리).

## 설계 요약

- 리스너: `snap-cli/src/server_args.rs`가 이미 `server` 서브명령을 뽑는다. `main.rs`의 `run_server`가 리스너 점화 지점이다. 라우팅 표는 `server/` 안에 두지 않고 진입 조립에서 만든다(서버 모듈은 신호 변환 정본 유지).
- 대화형 루프: `snap-cli`에 `chat` 서브명령을 추가한다(결정: 새 서브명령). 04-1 기획은 "대화형 모드(스트리밍 표시, Ctrl+C 턴 취소)"를 CLI에서 제공하는 것을 전제한다.
- 금지: 03·04 모듈 로직 복사, 키 값 로그, 코드 하드코딩 주소(오버레이).

## 착수 전 점검 항목 표

(결정 43 절차 4단계. 표가 비어 있거나 사용자 확인·결정 번호가 비어 있으면 승인 요청을 하지 않는다.)

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙(승인 전 코드 금지) | 승인 전에는 표만 채우고 멈춘다 | 확인 (2026-12-14) | 해당 없음 |
| `harness/PROJECT_RULES.md` 개발 규칙 | 상수·locale 자리, 100줄 트리거, OS별 파일 분리 | 리스너 조립과 대화 루프 조립은 변경 이유가 다르므로 파일로 나눈다 | 확인 (2026-12-14) | 해당 없음 |
| `harness/PROJECT_RULES.md` 착수 전 점검 게이트 | 결정 43 절차 4단계 | 이 표가 비어 있으면 승인 요청을 하지 않는다 | 확인 (2026-12-14) | 43 |
| 오버레이 엔드포인트 주소 금지 | 코드에 주소 하드코딩 금지 | 리스너 기본도 설정(`ServerSettings`)이 정본. 자동 발견 상수 예외는 해당 없음 | 확인 (2026-12-14) | 해당 없음 |
| `docs/DECISIONS.md` | 결정 2(루프백 기본·외부 공개는 설정+인증), 결정 23(무한 대기 금지), 결정 75(토큰 인증·만료는 착수 시 확정), 결정 76(루프백 평문·외부 시 TLS), 결정 77(POST+SSE), 결정 78(Axum 유지) | 리스너 점화 시 토큰 만료·TLS를 지금 열지 않으면 다시 볼 점이 열린다 — 범위에 넣을지 확인 필요 | 확인 (2026-12-14) | 2·23·75~78 |
| 04-3 `tasks.md` T1·T3·T4 | 리스너 점화·Axum 배선을 다음 작업으로 넘긴 기록 | 이 정리 작업이 그 다음 작업이다 | 확인 (2026-12-14) | 해당 없음 |
| 04-1~04-4 `tasks.md` | 표시·판정 재료 전부 시험 전용으로 확인됨 | 제품 루프 연결부가 없으면 04 범위가 실제로 못 돌아가는 채 닫힘 | 확인 (2026-12-14) | 해당 없음 |
| 상위 기획 AC | AC 2(세션 저장·이어 가기), AC 7(/models 교체)이 대화형 경로에서 성립해야 함 | 리스너·루프 연결 없이는 모의 서버 시험만 통과 | 확인 (2026-12-14) | 해당 없음 |

## 리스크

- 리스너를 켜면 네트워크 바인딩이 생기므로 새 권한이다. 사용자 지시(이 정리 작업)로 진행 허락을 받았다.
- 대화형 루프가 커지면 표시·판정 재료가 다시 섞이지 않게 파일로 나눈다.

## 작업계획

| 단계 | 작업 | 결과 |
|---|---|---|
| 1 | `server` 진입 배선: `ServerSettings`로 리스너 점화, 라우트 5종 배선, `rotate_token`·`tls_dir` 설정 그대로 전달 | `snap-cli/src/server_ignite.rs`·`server_run.rs`·`server_args.rs`, `main.rs` 분기. 리스너 점화 실패는 종료 코드 1 |
| 2 | `chat` 진입 배선: `CHAT_SUBCOMMAND`와 로케일 키(`CHAT_STARTED`·`CHAT_INPUT_PROMPT`·`CHAT_ENDED`·`CHAT_TURN_FAILED`)를 쓰는 입력→판정→루프→표시→지표 전순환 | `snap-cli/src/chat_args.rs`·`chat_run.rs`. 코어 부품(`classify_line`·`busy_step`·`run_turn`·`run_command`·`status_line_of`)만 이어 붙이고 로직 복사 없음 |
| 3 | 지적 보정: `is_path_string` 책임 분리, `TLS_CA_KEY_FILE` 주석 사실 정정, 문서 연쇄 4건 | `config/validate/values/server.rs`·`consts/server.rs`·문서 4종 |
| 4 | 검증: `cargo fmt --check`·`cargo clippy --all-targets -- -D warnings`·`cargo test -p snap-core` 전부 통과 | 통과 확인(2026-12-14). Windows·WSL 각 1회 게이트 통과(2026-12-14, 로그 `.local/logs/04-leak/`) |

## 작업 파일

| 파일 | 변경 |
|---|---|
| `crates/snap-cli/src/main.rs` | `server`·`chat` 분기 배선 |
| `crates/snap-cli/src/server_args.rs` | `server` 서브명령 파싱(기존) |
| `crates/snap-cli/src/server_ignite.rs` | 점화 재료 조립: 토큰 정책(`rotate_token`)·TLS(`tls_dir`)·리스너 점화 호출 |
| `crates/snap-cli/src/server_run.rs` | 런타임·구동·종료 배선 |
| `crates/snap-cli/src/chat_args.rs` | `chat` 서브명령과 `--model`·`--auto-approve` 파싱 |
| `crates/snap-cli/src/chat_run.rs` | 대화형 루프 전순환 조립, 턴 실패 이유 슬롯 채움 표시 |
| `crates/snap-cli/Cargo.toml` | `tokio-util` 의존 추가(턴 취소 토큰) |
| `crates/snap-core/src/server/listener/bind.rs` | `ServerService`의 `IntoFuture` 구현 |
| `crates/snap-core/src/run/mod.rs` | `build_context`·`build_registry` 재수출, `toolset` 모듈 선언 |
| `crates/snap-core/src/run/toolset.rs` | 턴 도구 등록 목록 조립 정본(`build_registry`), 단발·대화형이 함께 사용 |
| `crates/snap-core/src/run/once.rs` | 도구 등록을 `toolset::build_registry` 정본으로 이어 붙임 |
| `crates/snap-core/src/locale/en/run.rs`·`ko/run.rs` | `SERVER_STARTED`·`SERVER_RUNTIME_BUILD_FAILED` 문구 |
| `crates/snap-core/src/locale/en/interactive.rs`·`ko/interactive.rs`(신규) | `CHAT_*` 문구(시작·입력·종료·턴 실패) |
| `crates/snap-core/src/locale/mod.rs`·`en/mod.rs`·`ko/mod.rs`·`en/server.rs`·`ko/server.rs` | `interactive`·`server` 모듈 선언·재수출 |
| `crates/snap-core/src/config/validate/values/server.rs` | `is_path_string`을 경로 문자열 검사로 분리 |
| `crates/snap-core/src/config/types.rs`·`defaults.rs` | `ServerSettings`(5키)·`ContextSettings`, 기본값 함수 |
| `crates/snap-core/Cargo.toml` | 코어 의존 추가(`axum`·`getrandom`·`rcgen`·`tokio-rustls`·`rustls` 등 리스너·TLS 재료) |
| `crates/snap-core/src/consts/limits.rs`·`mod.rs` | 한도 상수·모듈 선언 |
| `crates/snap-core/src/consts/interactive.rs`·`interactive_exit.rs`(신규) | 대화형 상수·종료 코드 상수 |
| `crates/snap-core/src/agent/chat/mod.rs` | 대화형 부품 재수출 |
| `crates/snap-core/src/agent/chat/interactive.rs`·`interactive_busy.rs`·`interactive_input.rs`·`interactive_loop.rs`·`interactive_loop_step.rs`·`interactive_metrics.rs`·`interactive_turn.rs`·`interactive_turn_end.rs`·`interactive_turn_run.rs`·`interactive_types.rs`(신규 10종) | 대화형 루프 연결부 코어 재료(입력 판정·응답 중 취급·큐·턴 실행·표시·지표) |
| `crates/snap-core/src/server/mod.rs`·`session/types.rs` | 서버 모듈 선언·세션 타입 보강 |
| `crates/snap-core/src/server/listener/`(신규: `bind.rs`·`routes.rs`·`reply.rs`·`token.rs`·`tls.rs`·`mod.rs`) | 리스너 점화·라우트 배선·토큰 정책·TLS 재료를 이어 붙이는 층 |
| `crates/snap-core/tests/chat/main.rs`·`interactive_loop_materials.rs`·`interactive_loop_step.rs` | 대화형 루프 연결부 시험 |
| `crates/snap-core/tests/server/main.rs`·`listener_ignite.rs`·`routes_roundtrip.rs`·`tls_material.rs`·`token_policy.rs`·`materials/mod.rs` | 리스너·라우트·토큰·TLS 시험 |
| `Cargo.lock` | 의존 그래프 갱신(자동) |
| `crates/snap-core/src/consts/server.rs` | `TLS_CA_KEY_FILE` 주석을 사실에 맞게 정정 |
| `snap.example.jsonc` | `server` 칸 추가(5키 예시 안내) |
| `docs/plans/04-cli-session-context/01-interactive-session/spec.md` | `snap chat` 명령 명세 절 추가 |
| `docs/reviews/04/04-leak-unit.md` | 독립 리뷰 3라운드 PASS 기록 |

## DoD

- 리스너가 설정대로 뜨고 라우트 5종이 동작한다(모의 서버 시험).
- 대화형 루프가 입력 → 판정 → 루프 → 표시 → 지표를 돌린다(시험).
- 게이트 3종(Windows·WSL 각 1회) 통과, 리뷰 PASS.