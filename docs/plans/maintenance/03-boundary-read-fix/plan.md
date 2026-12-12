# 03 경계·읽기 상한·저장 보정

- 상태: 완료 (사용자 승인 2026-12-02. T1~T9·T11 완료. T10 구조 점검은 옛 표가 T11 이후 25종을 빼서 미커밋 90종 전수로 갈아엎었고 위반 12건이 나왔다. T12가 위반 12건(R1~R12) 분리를 끝내고 라운드별 독립 리뷰 PASS, 분리 후 전수 표 115종·위반 0건으로 갱신 `docs/reviews/03/structure-check.md`. 작업 단위 종합 리뷰 PASS(커밋 전) `docs/reviews/03/03-boundary-unit-t12.md` — 커밋 전 게이트 4종 Windows·WSL 각 종료 0. 결정 42·43·`harness/PROJECT_RULES.md` 반영. T13(잔여 4)은 PowerShell 모듈 경로를 `consts/spawn.rs` 상수로 빼서 보정하고 게이트 4종(fmt·clippy·test·deny)을 지금 트리에서 재실행해 Windows·WSL 각 종료 0, 자격 보존·복원 시험 통과로 완료. 기획 순번 03(03-6·03-3)과 02(02-9) 소속 유지보수 문서.

## 리서치 및 설계 근거

- stdin 차단(N6): Claude Code Bash는 `< /dev/null`로 stdin을 EOF로 만들고 도구 인자에 stdin 칸이 없다. Cursor IDE Shell은 비대화형 명령의 stdin을 닫도록 보정했다(2026-07). Cursor CLI Shell Mode는 대화형 프롬프트를 지원하지 않는다고 밝힌다. 우리 코드는 stdin을 지정하지 않아 부모 stdin을 상속하고, 경로 없이 `rg`를 부르면 입력을 기다려 실행 deadline을 채울 수 있다. 채택: 자식 `Stdio::null()`. 적용 위치: `crates/snap-core/src/tools/spawn/windows.rs`·`unix.rs`의 `spawn_command`(T2). 상세 한 줄은 `docs/RESEARCH.md`.
- 읽기 상한·구간 읽기: 기존 조사(OpenCode 페이지당 2,000줄·50KiB, Claude Code 초과 거부)를 재사용한다. 이번 보정은 기본 읽기 거부 미구현만 고친다(`docs/RESEARCH.md` 03 파일 읽기 상한 행).
- 자격 파일 권한·원자 저장·`.git` 쓰기: 학술 논문 신규 조사는 없다. 업계 관례·결정 21(`tempfile`·`persist`)·결정 24(실행 격리 보류와 분리된 파일 권한)를 설계 근거로 쓴다.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `docs/plans/03-agent-loop-tools/03-file-tools/spec.md`·`tasks.md` | AC 4 큰 파일 기본 읽기 거부, 경로 경계·심볼릭 링크 규칙 | (가) 2·3으로 등록. 읽기 상한 수치는 결정 27·28로 이미 확정 | 확인함 (2026-12-02) | 27·28 |
| `docs/plans/03-agent-loop-tools/06-run-command/spec.md` | `run_command`의 `working_dir` 경계·stdin 구분 | (가) 1로 등록. stdin 인자·승인 구분을 없애는 일은 (나) N6으로 확장 | 확인함 (2026-12-02) | 40 |
| `docs/plans/02-client/09/spec.md` AC 7 | 엔드포인트 이름 변경·삭제 시 자격 키 연동 | (가) 4로 등록. 두 파일 저장 순서(N4)가 따라옴 | 확인함 (2026-12-02) | 38 |
| `docs/DECISIONS.md` | 결정 21(`tempfile`·`persist` 교체 골격), 결정 24(실행 격리 보류) | 결정 21은 `sync_all` 보강(N5)으로 확장. 결정 24는 파일 접근 권한(N2)과 별개임을 확인 | 확인함 (2026-12-02) | 21·24·36·39 |
| `docs/RESEARCH.md` 03 행 | 파일 읽기 상한(2,000줄·50KiB), 설정·키 위치와 비밀 파일 차단, stdin 차단 업계 비교 | 읽기 상한은 기존 조사 재사용, stdin 차단은 (나) N6 근거로 채택 | 확인함 (2026-12-02) | 27·40 |
| `harness/HARNESS.md`·`harness/PROJECT_RULES.md` | 승인·안전 6원칙, 커밋·병합 규칙, 구조 점검 규칙, SRP·플랫폼 분기 규칙 | 커밋 전 계획 문서 정리·게이트 4종·WSL 검증을 커밋 단계로 둠. 구조 점검을 T10·T11로 추가 | 확인함 (2026-12-02) | 42·43 |
| `docs/PLAN.md`·`docs/INDEX.md` | 02·03 기획 상태, 선행 계획 인계·잔여 | 02-9 잔여(AC 7)와 03-3·03-6 잔여(경계·stdin)를 이 유지보수로 인계 | 확인함 (2026-12-02) | 38·40 |
| `docs/plans/03-agent-loop-tools/07-process-tree/spec.md` | Job Object·프로세스 그룹 정본, AC 4 트리 정리 | (나) N7은 이 계획 범위가 아니라 03-7로 이관 | 확인함 (2026-12-02) | 41 |
| (나) 새 요구 7건 (N1~N7) | 우리 문서에 규칙이 없는 새 요구 | N1 미적용, N2·N3·N4·N5·N6 적용, N7 03-7 이관 | 확인함 (2026-12-02 사용자 지시) | 36·37·38·39·40·41 |

## 목적

코드가 우리 기획 문서를 구현하지 못한 곳을 고친다. 이 문서의 모든 항목을 두 갈래로 나눈다.

- (가) spec-코드 불일치: 우리 spec·결정이 이미 정한 규칙을 코드가 구현하지 않은 것. 근거가 있으니 그대로 고친다.
- (나) 새 요구: 우리 문서에 규칙이 없는 것. 코드가 더 좁게 만든 것을 넓히는 일이다. 결정 번호를 먼저 찍고 사용자 승인을 받은 뒤에만 구현한다.

(나) 항목 판단은 2026-12-02 사용자 지시로 확정됐다. N2·N3·N4·N5·N6 적용, N1 미적용, N7은 03-7 이관.

## (가) spec-코드 불일치

| 번호 | 결함 | 우리 근거 |
|---|---|---|
| 1 | `run_command`가 작업 폴더 경계를 검사하지 않는다. `working_dir` 인자를 그대로 붙여 쓴다 | 03-3 spec "경계 판별은 파일 도구 전체가 쓰는 한곳 정본 모듈에서 한다". `run_command`만 그 정본(`guarded_root`)을 쓰지 않는 예외로 남았다 |
| 2 | `read_file`이 상한 넘는 파일 기본 읽기를 거부하지 않는다 | 03-3 spec AC 4 "큰 파일 기본 읽기 거부와 구간 읽기(`offset`·`limit`)가 동작한다". 코드는 앞부분만 읽고 잘림 표시만 낸다 (`crates/snap-core/src/tools/page.rs`) |
| 3 | 파일을 열 때 심볼릭 링크·재파점과 연 뒤 위치를 다시 확인하지 않는다 | 03-3 spec "`..`, 절대 경로, 심볼릭 링크로 작업 폴더 밖을 가리키는 요청은 거부한다". 코드는 `canonicalize` 한 번으로 판정한다 (`crates/snap-core/src/tools/guard/path.rs`) |
| 4 | 엔드포인트 이름 변경·삭제 연산이 자격 파일 키를 함께 고치지 않는다 | 02-9 spec AC 7 (2026-12-02 추가). `crates/snap-core/src/config/save/endpoint.rs`에 이름 변경 연산이 없고 `remove_endpoint`가 자격 키를 지우지 않는다 |
| 5 | 계획 단계에서 정한 결정이 결정 인덱스 번호 없이 plan·spec·tasks 본문에만 있다 | 읽기 상한(줄 2,000 + 바이트 50KiB), 결과 상한 8,192자, wake 주기 30초, 승인 규칙 저장 보안, 체크포인트 커밋 기준, 심볼 도구 7종, 스크립트 기록·한도·컨텍스트 요약, 백그라운드 상태 3구분, 델타 누적 단일 경로. HARNESS 6원칙 5번·결정 기록 규칙 위반 |
| 6 | 03 세부 기획 착수 전 점검 절차를 지키지 않았다 | PROJECT_RULES 착수 전 점검 규칙. 논문·리서치·하네스·결정 기록을 읽는 데 그쳤고, 점검 결과를 사용자에게 확인받지 않았고 결정 번호로 남기지도 않았다 |

## (나) 새 요구 (2026-12-02 사용자 판단 반영)

| 번호 | 요구 | 판단 | 근거 |
|---|---|---|---|
| N1 | `read_file` 바이너리 구별 거부 | 미적용 | 사용자 지시 (2026-12-02). 코드는 UTF-8 복호화 실패를 일반 읽기 실패로만 내는 상태를 유지한다 |
| N2 | 자격 파일 권한 보호 (Linux 0o600, Windows 접근목록) | 적용 | Linux는 기본 생성 권한이 0o644라 다른 계정이 자격 파일을 읽을 수 있다. Windows는 폴더 상속이라 실해가 적지만 접근목록으로 좁힌다. 결정 24의 "실행 격리 보류"와 별개인 파일 접근 권한이다 |
| N3 | `.git` 경로 쓰기 거부 | 적용 | 03-3 spec은 grep·glob의 `.git` 제외만 적었다. `write_file`·`edit_file` 거부를 더한다 |
| N4 | 두 파일 저장 순서 (검증 → 자격 교체 → 설정 교체)와 부분 실패 표시 | 적용 | (가) 4의 이름 변경·삭제 키 연동을 구현하면 두 파일을 함께 고치는 경로가 생기고, 그 경로의 순서 규칙이 따라온다 |
| N5 | 임시 파일 원자 교체 전 디스크 반영 (`sync_all`) | 적용 | `tempfile::NamedTempFile::persist`는 디스크 반영을 보장하지 않는다 |
| N6 | 자식 표준 입력 차단 | 적용 | 2026-12-02 사용자 지시. 업계 비교: Claude Code Bash 도구는 `< /dev/null`로 stdin을 EOF로 만들고 도구 인자에 stdin 칸이 없다. Cursor IDE Shell 도구는 비대화형 명령의 stdin을 닫도록 보정했다(2026-07). Cursor CLI Shell Mode는 "대화형 프롬프트는 지원하지 않는다"가 공식 규칙이다. 우리 코드는 stdin을 지정하지 않아 부모 stdin을 상속하고, 이는 `rg`가 경로 없이 부르면 입력을 기다려 600초 deadline을 채우는 경로와 같다 |
| N7 | 자식 드롭 시 종료 | 이관 (03-7) | 03-7 spec가 Job Object(`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`)·Linux 프로세스 그룹 시그널을 정본으로 두고 AC 4에 트리가 정리됨을 확인한다. 이 계획에서 따로 다루지 않는다 |

## 범위(In)

(가) 1~6을 구현·문서 정합 대상으로 한다. (나)는 N2·N3·N4·N5·N6를 구현 대상으로 하고, N1은 미적용, N7은 03-7로 이관한다.

## 비범위(Out)

- 프로세스 트리 종료(Job Object) 구현: 03-7.
- 백그라운드 전환·주기 확인 구현: 03-9.
- 승인 규칙 테이블·패턴 허용 구현: 03-10.
- grep 결과 상한 수치 변경: 8,192자 유지.
- `.gitignore` 규칙 해석: 계속 미적용.
- 홈 폴더 아래 `.ssh`·`.aws` 계열 차단: 작업 폴더 밖.
- `harness/PROJECT_RULES.md`·`harness/HARNESS.md`·AGENTS.md 마커 블록 수정: 승인 없이는 하지 않는다.

## 리스크

- 경계 거부는 승인자 확인과 별개다. 순서를 "경계 먼저, 승인 나중"으로 고정한다.
- 큰 파일 기본 읽기 거부는 기존 시험의 잘림 단정을 바꾸는 일이다. 잘림을 보는 시험은 구간 읽기 시험으로 자리를 옮긴다.
- 자격 파일 권한을 좁히면 기존에 만들어진 자격 파일은 권한이 그대로다. 새로 만드는 파일만 좁히고 기존 파일은 사용자 판단으로 둔다.
- N6 stdin 차단은 03-6 spec 6줄의 "선택으로 작업 디렉터리·stdin 여부" 인자와 14줄의 "stdin 쓰기" 승인 구분을 없애는 일이다. spec을 먼저 고치고 코드를 고친다. 대화형 명령(`ssh`·`apt install` 확인 프롬프트·편집기)은 이 보정 뒤로 입력을 받지 못한다. 업계(Claude Code·Cursor)가 의도적으로 배제한 동작이다.
- N2 Windows 접근목록 조립은 조립 실패 경로를 다뤄야 한다. 조립에 걸리면 자격 파일 쓰기를 거부하고 이유를 밝힌다.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 결정 번호 찍기 | (나) N2·N3·N4·N5·N6 규칙과 (가) 5 항목의 규칙·근거·다시 볼 점을 `docs/DECISIONS.md`에 새 번호로 기록하고, spec·plan에 반영할 내용을 정리한다. N1 미적용·N7 03-7 이관도 기록에 남긴다 | 코드 변경, PROJECT_RULES 수정 | 결정 기록과 반영 목록 | 참조 항목·연결 문서 대조 | 사용자 판단 (2026-12-02 완료) |
| T2 run_command 경계·stdin | `working_dir` 인자 경계 검사 (03-3 정본 `guarded_root` 재사용, 거부 사유 문구는 locale 키), 자식 stdin 차단 (`Stdio::null()`) | 트리 종료(03-7), 승인 규칙 변경 | 경계 시험·stdin 시험 | cargo fmt/clippy/test (Windows·WSL) | (가) 1, N6 |
| T3 read_file 큰 파일 거부 | 기본 읽기 상한 초과 거부 + `offset`·`limit`·`grep` 안내 문구(locale). 구간 읽기 잘림 표시는 유지 | 상한 수치 변경 | 거부 시험·안내 시험 | cargo fmt/clippy/test | (가) 2 |
| T4 열기 검사 보강 | 부모 탈출·재파점 검사, 연 뒤 실제 위치 재확인, 배타적 생성 | 기존 경로 검사 헬퍼 대체(보강만), OS별 코드 본문 혼합 | 열기 검사 보강과 왕복 시험 | cargo fmt/clippy/test | (가) 3 |
| T5 02-9 잔여 (이름 변경·삭제 키 연동) | 엔드포인트 이름 변경 연산에서 자격 키 이름을 함께 바꾸고, 삭제 연산에서 그 키를 지운다 | 키 값·주석 보존 규칙 변경, 저장 골격 재설계 | 연동 코드와 왕복 시험 | cargo fmt/clippy/test | (가) 4 |
| T6 문서 정합 | 03-3 spec AC 4 거부 정본 확정, 결과 상한 8,192자 기록, 03-6 spec에 경계 AC 추가, 03 계획 세부 작업 표 갱신, (가) 5의 결정 번호를 plan·spec·tasks가 가리키게 한다 | 코드 변경, 수치 변경 | 문서 정합 반영 목록 | 참조 항목·AC 정합 대조 | T2·T3 |
| T7 (나) 확정 항목 구현 | N2 자격 파일 권한(Linux 0o600·Windows 접근목록, OS별 파일 분리), N3 `.git` 쓰기 거부, N4 두 파일 저장 순서와 부분 실패 표시, N5 `sync_all` 구현 | 저장 골격 재설계, PROJECT_RULES 수정, N1 바이너리 구별, N7 트리 종료 | 항목별 시험 | cargo fmt/clippy/test (Windows·WSL) | T1 |
| T8 하네스 규칙 제안 (사용자 승인 전용) | PROJECT_RULES에 추가할 규칙(리뷰 확인 단위 표·grep 전수 확인 절차, 착수 전 점검 게이트)을 제안 문안으로만 제시한다 | 승인 전 PROJECT_RULES·HARNESS·마커 수정 | 제안 문안과 승인 기록 | 참조 항목 대조 | 사용자 승인 |
| T9 이후 문서 정리 (마지막) | 작업 단위 전체 리뷰 PASS 뒤에 상태 줄 갱신: 이 문서, 03-6·03-3·02-9 plan·spec·tasks, `03-agent-loop-tools.md`, `docs/PLAN.md`, `docs/RESEARCH.md` | 수치·동작 변경, 커밋·푸시·병합, 코드 수정 | 갱신된 상태 줄과 반영 목록 | 참조 항목 대조 | T2~T7, 전체 리뷰 PASS |
| T10 구조 점검 (전수 갈아엎기) | 옛 표가 T11 이후 25종을 빼서 미완료로 드러나, 미커밋 90종 전수를 열어 책임 표를 다시 쓴다 | 코드 수정, 대상 축소 | 전수 표 90종 + 위반 12건 목록 | 표 행 = 대상 수 대조, 주석 전용 경량 게이트 | T11 |
| T12 위반 12건 분리 | 표 위반 12건(R1~R12)을 파일·폴더 분리로 해소한다 (타입·로직 동거, 책임 둘, 시험 요구 몰림) | 동작·공개 API 변경, 시험 내용 삭제 | 분리 파일·`mod.rs` 갱신·새 전수 표 | 게이트 3종 Windows·WSL, 시험 개수 유지 | T10 |

## AC

1. `run_command`에 작업 폴더 밖 `working_dir`을 주면 명령이 실행되지 않고 경계 밖 사유로 거부됨을 테스트로 확인한다.
2. `run_command`가 실행한 자식은 표준 입력을 읽지 못함을 테스트로 확인한다(입력을 요구하는 명령이 대기하지 않고 끝남).
3. `read_file`이 상한을 넘는 파일을 기본 읽기하면 거부하고, 결과에 `offset`·`limit` 구간 읽기와 `grep` 안내가 남음을 테스트로 확인한다.
4. `read_file`이 `offset`·`limit` 구간 읽기에서는 잘림 표시를 그대로 냄을 테스트로 확인한다.
5. 파일을 열 때 부모 탈출·재파점으로 판정되면 거부하고, 연 뒤 실제 위치가 요청 경로와 다르면 거부함을 테스트로 확인한다.
6. 엔드포인트 이름 변경 연산 뒤에 `credentials.jsonc`의 그 키 이름이 함께 바뀌고, 삭제 연산 뒤에 그 키가 지워짐을 테스트로 확인한다.
7. `write_file`·`edit_file`이 `.git` 경로를 포함하면 거부함을 테스트로 확인한다.
8. 자격 파일을 만들면 소유자만 읽을 수 있는 권한이 설정됨을 테스트로 확인한다(Linux 모드 0o600, Windows 접근목록 확인). Windows 접근목록 조립에 걸리면 쓰기를 거부하고 이유를 밝힘을 확인한다.
9. 설정과 자격을 함께 고치는 저장에서 검증에 걸리면 두 파일 모두 그대로이고, 자격 교체 뒤 설정 교체에서 걸리면 자격이 바뀐 상태를 오류 문구가 밝힘을 테스트로 확인한다.
10. 임시 파일 교체가 데이터를 디스크에 반영한 뒤에 원본과 바뀜을 테스트로 확인한다.
11. `docs/DECISIONS.md`에 (가) 5의 결정 항목과 (나) N2·N3·N4·N5·N6 규칙, N1 미적용·N7 03-7 이관 기록이 번호·근거·다시 볼 점·상태로 기록돼 있음을 문서 대조로 확인한다.
12. PROJECT_RULES 제안 문안을 사용자에게 제시했고, 승인 기록 없이 PROJECT_RULES를 고치지 않았음을 확인한다.
13. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 시험 계획

- 경계: `working_dir`에 `..`·절대 경로·작업 폴더 밖 경로를 주고 미실행을 확인한다. 승인 표식을 준 상태에서도 경계에 먼저 걸림을 확인한다.
- 읽기: 상한 초과 기본 읽기 거부와 안내 문구, 구간 읽기 잘림 유지.
- 열기: 심볼릭 링크·재파점 거부, 연 뒤 위치 불일치 거부.
- stdin: 입력을 요구하는 짧은 명령을 Windows·Linux 각각에서 실행해 대기 없이 끝남을 확인한다.
- 자격: 이름 변경·삭제 왕복 시험은 임시 폴더(`tempfile`)에서 하고 네트워크는 쓰지 않는다. 새 자격 파일의 소유자 외 접근 불가(Linux 모드·Windows 접근목록)를 확인한다.
- `.git` 쓰기: `write_file`·`edit_file`에 `.git` 경로를 주고 거부를 확인한다.
- 저장 순서: 검증 실패 시 두 파일 미변경, 자격 교체 뒤 설정 교체 실패 시 부분 실패 표시를 확인한다.
- 가짜 승인자를 주입하고 확인한다. 실제 명령은 임시 스크립트 없이 짧은 표준 명령만 쓴다.

## 문서 영향

- `docs/plans/03-agent-loop-tools/06-run-command/spec.md`: 경계 AC 추가. 인자 절의 "선택으로 작업 디렉터리·stdin 여부"를 "stdin은 닫는다"로 고치고, 14줄의 "stdin 쓰기" 승인 구분을 뺀다.
- `docs/plans/03-agent-loop-tools/03-file-tools/spec.md`: AC 4 거부 정본 확정, 상한 수치 기록, `.git` 쓰기 거부 AC 추가.
- `docs/plans/03-agent-loop-tools.md`: 범위(In)에 결과 상한 수치 기록.
- `docs/plans/03-agent-loop-tools/06-run-command/plan.md`·`tasks.md`: 이 작업 단위 연결 기록.
- `docs/plans/02-client/09/plan.md`: AC 7(이름 변경·삭제 키 연동) 추가 완료(2026-12-02).
- `docs/plans/02-client/01/spec.md`·`09/spec.md`: 자격 파일 권한 규칙 추가.
- `docs/DECISIONS.md`: (가) 5 항목과 (나) N2·N3·N4·N5·N6 규칙, N1 미적용·N7 03-7 이관 기록.
- `docs/RESEARCH.md`: stdin 차단 근거(Claude Code·Cursor 비교) 반영 위치 기록.
- `docs/PLAN.md`: 03·02 상태 갱신은 T9에서.

## 잔여

| 번호 | 잔여 | 근거 | 처리 시점 |
|---|---|---|---|
| 1 | Windows 675 / WSL 674 시험 수 차이: `crates/snap-core/tests/key_ops/permissions/reject.rs`의 `#[cfg(windows)]` 전용 시험 1종이 유닉스 빌드에서 빠진다. PROJECT_RULES의 "OS별 실경로 시험은 양쪽에 함께 둔다"에 걸리는 기존 항목 | `docs/reviews/03/03-boundary-t12-r4-r1.md` 잔여 메모 | 해소 (03-7 r6, 2026-12-04): `tests/key_ops/permissions/new/unix.rs`에 같은 책임 시험 `new_credentials_write_failure_leaves_no_file` 추가. Windows 680 / WSL 681 |
| 2 | `crates/snap-core/src/config/save/endpoint/linked.rs`의 `prepare_config` 읽기 클레임이 `crates/snap-core/src/config/save/validated.rs`의 `read_config_text`와 중복 (레거시) | `docs/reviews/03/03-boundary-t12-r2-r1.md` 이전 메모 | 해소 (03-7 r6, 2026-12-04): `validated.rs`의 `read_config_text`를 `pub(crate)`로 열어 읽기 정본 한곳으로 만들고 `linked.rs`의 자체 클레임을 제거 |
| 3 | 시험 재료 상수 `TWO_KEYS` 중복: `crates/snap-core/tests/key_ops/update.rs`·`remove.rs`가 자체 정의 (정본은 `key_ops/materials.rs`, `endpoint_ops/materials.rs`에도 정본 있음). R8이 만든 신규 중복은 아님 | `docs/reviews/03/03-boundary-t12-r8-r1.md` 지적 2 | 해소 (03-7 r6, 2026-12-04): `key_ops/update.rs`·`remove.rs`와 `endpoint_ops/link.rs`의 자체 정의를 지우고 재료 정본을 재사용 |
| 4 | Windows CI runner에서 자격 파일 보존·복원이 실패한다. 원인은 PowerShell `Get-Acl` 모듈 로딩 실패 (CI 기본 셸이 PowerShell 7이라 그 셸이 만든 `PSModulePath`을 물려받은 `powershell.exe` 5.1이 보안 모듈을 못 읽음). 자식으로 나가는 PowerShell의 `PSModulePath`를 5.1 표준 경로로 지정해 원인을 없앤다. `icacls /restore`로 바꾸는 안은 시도했으나 `SeRestorePrivilege`(관리자 토큰) 요구로 일반 사용자 환경에서 성립하지 않아 폐기했다 | PR #25 Windows 게이트 실패 4종 (`link::*`, `order::partial::*`, `order::success::*`) 로그의 `detail` 메시지, `whoami /priv`에 `SeRestorePrivilege` 없음 | T13 (이 계획에서 처리) |

## 완료 정의

각 작업은 T1~T9의 검증 명령과 독립 리뷰 지적 0건, 연결 문서 확인을 모두 충족한 상태다. 작업 단위 전체는 AC 충족, 게이트 3종 통과, 작업 단위 종합 리뷰 PASS로 판정한다.

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03-boundary-read-fix/T1-decisions.md` | (나) 확정 항목·(가) 5 결정 번호 기록 | 완료 |
| `docs/tasks/03-boundary-read-fix/T2-run-boundary-stdin.md` | run_command 경계·stdin 차단 | 완료 |
| `docs/tasks/03-boundary-read-fix/T3-read-reject.md` | read_file 큰 파일 거부 | 완료 |
| `docs/tasks/03-boundary-read-fix/T4-open-path.md` | 열기 검사 보강 | 완료 |
| `docs/tasks/03-boundary-read-fix/T5-key-rename-link.md` | 02-9 잔여 이름 변경·삭제 키 연동 | 완료 |
| `docs/tasks/03-boundary-read-fix/T6-doc-sync.md` | 문서 정합 | 완료 |
| `docs/tasks/03-boundary-read-fix/T7-approved-items.md` | (나) 확정 항목(N2·N3·N4·N5) 구현 | 완료 |
| `docs/tasks/03-boundary-read-fix/T8-harness-proposal.md` | 하네스 규칙 제안 (승인 전용) | 완료 |
| `docs/tasks/03-boundary-read-fix/T9-doc-cleanup.md` | 이후 문서 정리 (마지막) | 완료 |
| `docs/tasks/03-boundary-read-fix/T10-structure-check.md` | 구조 점검 (잔여) | 완료 |
| `docs/tasks/03-boundary-read-fix/T11-structure-fix.md` | 구조 점검 위반 13건 보정 | 완료 |
| `docs/tasks/03-boundary-read-fix/T12-structure-fix.md` | 구조 점검 위반 12건 분리 (R1~R12) | 완료 |
| `docs/tasks/03-boundary-read-fix/T13-powershell-module-path.md` | Windows 자격 보존·복원 PowerShell 모듈 경로 보정 (잔여 4) | 완료 |

