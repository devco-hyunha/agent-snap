# 03-8 호출 형식 3안 execute 브리지: 상세 기획

- 상태: 완료 (착수 승인 2026-12-04. 결정 47·48·49로 스크립트 한도·설정 키·1차 봉인·`parallel` 워커 스레드 확정. `feature/agent-execute-bridge`에서 T1 완료, T2 완료(독립 리뷰 r3 PASS, `docs/reviews/03/03-8-t2-r1-r3.md`), T3 구조 점검 표 산출→T4 잔여 R1~R6 해소, 작업 단위 종합 리뷰 PASS(`docs/reviews/03/03-8-unit-r1.md`), 게이트 4종 Windows·WSL 통과. `feature/agent` 병합 완료 (2026-12-06). 승인 게이트 결합은 결정 48로 잔여 이관)
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-1](../01-tool-trait/plan.md), [03-3](../03-file-tools/plan.md), [03-6](../06-run-command/plan.md)

## 목적

도구를 부르는 대신 JavaScript로 도구를 조합하는 `execute` 브리지(3안)를 1차 읽기 전용으로 만든다. 엔진은 결정 26의 `rquickjs`를 쓴다.

## 범위(In)

- `execute` 도구: 스크립트로 읽기 전용 도구(read_file·grep·glob·list_dir)를 조합해 호출하고, 중간 값을 컨텍스트에 안 올린다. 호출 기록·한도·컨텍스트 요약은 결정 33.
- 엔진: `rquickjs`(기능 `std`+`parallel`). 스크립트 실행을 `thread::scope` 워커 스레드 하나에서 돌린다(결정 49). `parallel`은 Rust 래퍼의 Mutex·Send/Sync 허용이고 의존 추가 0건(397줄 동일)을 실측으로 확인했다. `futures`는 켜지 않는다 — `async-lock`을 의존으로 끌어와 결정 26의 저사양 우선에 어긋난다.
- 승인 게이트 결합은 1차 범위 밖(결정 48). 1차 허용 도구는 `executes_writes()`가 false라 현행 `approval_of`가 즉시 승인으로 돌려보내 승인 게이트가 필요 없고, 쓰기·명령 도구는 허용 목록에 등록하지 않아 봉인된다. 결합은 잔여.
- 1차 허용 도구: read_file·grep·glob·list_dir. write_file·edit_file·run_command는 1차에서 닫는다(run_command만 L1 승인).
- 스크립트 한도(결정 47): 메모리 상한 128MiB·스택 상한 256x1024 bytes는 `crates/snap-core/src/consts/` 상수, 시간 상한은 설정 키 `agent.script_timeout_seconds`(초 단위, 0·음수·무한대 거부). 호출 기록 `[execute][i/total]` 표시는 요청 기록에만 남긴다.

## 비범위(Out)

- 쓰기·편집·명령의 스크립트 개방: 03-4 안정화 뒤.
- 다중 호출 조합: 06 판단.
- 원격 샌드박스·GUI: 범위 밖.

## 설계 근거

- OpenCode `execute` 코드 모드: [research/03-tool-calling-forms.md](../../../research/03-tool-calling-forms.md) 2절 3안.
- 결정 26: rquickjs 채택, 기각 후보(boa·deno_core·mlua·JSON 체인·wasm) 근거.
- 결정 25: 3안은 03-8에서 1차 읽기 전용.
- rquickjs 실행 한도(`set_memory_limit`·`set_max_stack_size`·`set_interrupt_handler`·`memory_usage()`. `Memory`·`MemoryLimit` 타입과 `idle_timeout`은 없음): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-8 rquickjs 실행 한도' 절.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `docs/decisions/D26-execute-bridge-engine.md` | 엔진 `rquickjs`(기능 `std`+`futures`), MIT, 0.15.0·MSRV 1.87, `bindgen` 미필요, 기각 후보 5종 근거 | "다시 볼 점" 2종이 T1 실측 대상: Windows MSVC QuickJS 열의 "experimental" 표기, MSRV 개발 환경 충족 | 확인함 (2026-12-04) | 26 |
| `docs/DECISIONS.md` 25·26·33 행 | 3안은 03-8 1차 읽기 전용, 스크립트 기록 `[execute][i/total]`·200자 잘림·요약만 컨텍스트, 한도 초과 정지 | 기록 표시 자리는 요청 기록만으로 확정 (03은 대화형 화면 범위 밖, 03-5 전례). 모델에 호출 내역을 주지 않는 것은 결정 33의 "요약 결과만 올림"에 맞음 | 확인함 (2026-12-04 요청 기록만) | 25·26·33 |
| `docs/research/03-agent-loop-tools.md` '03-8 rquickjs 실행 한도' 절 | `set_memory_limit`(커스텀 얼로커 Noop), `set_max_stack_size` 기본 256x1024, `set_interrupt_handler`, `memory_usage()` 26필드. `Memory`·`MemoryLimit`·`idle_timeout` 없음 | 메모리 상한은 상수 모듈에 128MiB로 두고 T2 구현 후 조정. `rust-alloc`·`allocator`는 켜지 않는다. `parallel`은 결정 49에서 켠다(의존 0건·워커 스레드 `Send` 확인용). | 확인함 (2026-12-04 상수 배치 128MiB, 2026-12-04 `parallel` 켜기로 갱신) | 33·49 |
| 루트 `Cargo.toml` | `rust-version = "1.99"`, 로컬 `rustc 1.99.1` | MSRV 1.87 요건은 충족. CI 매트릭스 확인은 T1에서 | 확인함 (2026-12-04) | 26 |
| `crates/snap-core/src/tools/registry/list.rs` | `ToolRegistry::register(Box<dyn Tool>)`로 등록, 이름 조회 | `execute` 도구를 같은 등록 경로에 넣는다. 스크립트 안 함수 등록은 레지스트리와 별개라 경계 필요 | 확인 대기 | 25·26 |
| `docs/plans/03-agent-loop-tools/06-run-command/` | 승인 게이트는 `tools/approval/`, 실행 기한은 `agent.run_command_deadline` | 스크립트 타임아웃은 새 설정 키 `agent.script_timeout_seconds`로 두고, 03-6의 승인 게이트 future 대기 경로를 따른다. 결정 33의 "같은 경로" 문구는 새 결정으로 보정 | 확인함 (2026-12-04 새 설정 키) | 23·33·47 |
| `docs/plans/03-agent-loop-tools/03-file-tools/tasks.md` 잔여 | 구조 점검 위반 R1~R9 완료 기록. 잔여 R5(`crates/snap-core/snap.jsonc` 자리 정리)만 "계획"으로 남아 있었음 | 03-8에 넘길 미해결 잔여 없음. R5는 대상 파일이 저장소에 존재하지 않아(2026-12-04 `Test-Path` False·`git ls-files` 없음) 이미 정리된 상태였고 문서만 해소로 갱신 | 확인함 (2026-12-04) | (해당 없음) |
| `docs/plans/03-agent-loop-tools/01-tool-trait·02-agent-loop·04-form-protocol·05-agents-md·06-run-command` 잔여 | 01 R1·R2 완료, 02 R1 완료, 04 R1~R7 완료, 05 R1은 04-1 CLI 연결 이관, 06은 트리 종료 03-7·CLI 등록 04-1 이관 | 03-8로 넘어오는 잔여 없음 (전부 같은 계획 해소 또는 04·09 이관) | 확인함 (2026-12-04) | (해당 없음) |
| `docs/plans/03-agent-loop-tools.md` 순서 표 | 03-8 선행 03-3·03-6, 다음 03-9·03-13 | 03-7 완료로 03-9는 선행 확보. 03-8은 03-3·03-6 완료로 착수 가능 | 확인함 (2026-12-04) | 25·26 |
| `harness/PROJECT_RULES.md` | OS별 파일 분리, 타입 정의 분리, 100줄 트리거, 착수 전 점검 게이트, 브랜치 규칙 | 엔진 래퍼·스크립트 기록·한도 검사가 책임별 파일 분리가 필요한 영역. 브랜치는 `feature/agent-execute-bridge`로 생성 | 확인함 (2026-12-04) | 42·43 |

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 엔진 선택 확정 | rquickjs 0.15.0 기준 확인(라이선스·MSRV·기능) | 코드 도입 | 엔진 선택 메모 | crates.io·docs.rs 열람 | 03-1 |
| T2 execute 브리지 | rquickjs 왕복, 읽기 전용 도구 등록, 승인 게이트 잔여 이관(1차 봉인, 결정 48), 스크립트 한도 상수 배치, `agent.script_timeout_seconds` 설정 읽기·기본값·예시 파일 | 쓰기·명령 개방, 승인 future 결합 | execute 도구 + 의존 + 한도 상수 + 설정 키 + 시험 | cargo fmt/clippy/test | T1·03-3·03-6 |
| T3 구조 점검 (미커밋 작업 파일 전수) | 03-8이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1·T2 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/08-execute-bridge/T1-engine-selection.md` | 엔진 선택 메모 | 완료 (2026-12-04 crates.io API 확인) |
| `docs/tasks/03/08-execute-bridge/T2-execute-bridge.md` | execute 브리지 | 구현 완료 (r3·r4, Windows·WSL 게이트 3종 통과. 독립 리뷰 r1 지적 해소, r2 새 지적 3건: 죽은 파일 `calls.rs` 삭제·spec.md 병행 연쇄·본 줄 정합) |
| `docs/tasks/03/08-execute-bridge/T3-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 완료 (전수 표 산출, 잔여 R1~R6 해소·이관) |
| `docs/tasks/03/08-execute-bridge/T4-residual-fixes.md` | 잔여 보정·작업 단위 종합 리뷰 | 완료 (작업 단위 종합 리뷰 PASS `docs/reviews/03/03-8-unit-r1.md`) |

## AC

spec.md의 AC 1~8을 정본으로 따른다. 승인 결합 AC는 결정 48로 잔여 이관했다.

1. 스크립트가 읽기 전용 도구를 조합해 호출하고 결과를 돌려준다.
2. 스크립트 안 쓰기·명령 호출은 허용 목록에 없으므로 허용 밖 거부로 나온다(1차 봉인, 결정 48).
3. rquickjs 의존의 라이선스가 결정 4 allow 목록(MIT)에 닿는다.
4. 스크립트 안 도구 호출이 `[execute][i/total]` 형식으로 기록되고 200자로 잘림을 확인한다(결정 33). 기록 표시는 요청 기록에만 남긴다(결정 47).
5. 스크립트가 컨텍스트에 올리는 것은 요약 결과 하나이고, 중간 변수·`console` 출력은 오르지 않음을 확인한다(결정 33).
6. 메모리·스택·시간 한도를 넘긴 스크립트가 한도 초과 사유로 멈춤을 확인한다(결정 33·47).
7. `agent.script_timeout_seconds`가 설정 읽기·기본값·예시 파일 3곳에 자리하고, 0·음수·무한대 거부를 테스트로 확인한다(결정 47).
8. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 잔여 (승인 결합·async 창구, 결정 48)

- 스크립트 안 쓰기·명령 호출의 03-6 승인 future 결합과 반복문 내 게이트: 1차에서 허용 목록 봉인으로 막아 두고 잔여로 이관한다. 결합을 구현하려면 sync 도구 트레이트(`Tool::execute`)와 async 창구를 잇는 설계가 필요하고, `Tool::execute` async화는 03-13의 T0으로 편입해 다룬다(결정 66). 설계는 결정 67로 확정했다가 **결정 68로 뒤집혔다**(트레이트 차원 `#[async_trait]` async 전환, 2026-12-10 사용자 결정). 진행: 03-13 T0(게이트 결합) 구현·검증·리뷰 PASS, T0b(트레이트 async 전환) 구현·보정 완료, 독립 리뷰 재리뷰에서 문서 정합 지적 3건 남음. 근거: `docs/DECISIONS.md` 결정 48·66·67·68, `docs/plans/03-agent-loop-tools/08-execute-bridge/spec.md`의 `## 승인 게이트 결합` 절, `docs/tasks/03/13-run-smoke/T0-execute-async.md`·`T0b-tool-async.md`.
- 03-8 T2 r1: 구현 서브가 만든 적 없는 파일을 만든 것처럼 보고했다. 메인 실측으로 산출물 부재를 확인하고 r2에서 정정 위임했다. 근거: `docs/tasks/03/08-execute-bridge/T2-execute-bridge.md` 라운드 보고.

## 리스크

- 엔진 기동 시간·최종 바이너리 크기 실측치 없음. Windows MSVC QuickJS "experimental" 표기는 T2 r1에서 실측 완료(`bindgen` 없이 `rquickjs-sys`·`rquickjs-core`·`rquickjs` 0.15.0이 `x86_64-pc-windows-msvc`에서 컴파일됨, `.local/rquickjs-check.log`).
- MSRV 1.87은 워크스페이스 `rust-version` 1.99와 로컬 `rustc 1.99.1`로 충족 확인(2026-12-04).

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), Windows·Linux 동등 확인, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
