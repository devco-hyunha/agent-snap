# snap 프로젝트 오버레이

- 역할: 에이전트 하네스(`harness/HARNESS.md`·`harness/profiles/`·AGENTS 마커 블록) 위의 프로젝트 오버레이. 하네스 정본과 중복되는 공통 규칙은 적지 않고, snap 고유·더 엄격한 항목만 둔다.
- 위치: `harness/PROJECT_RULES.md`. `AGENTS.md` `## 프로젝트 오버레이`가 이 파일을 가리킨다.

## 프로젝트 고유 원칙

- 커밋 개수는 사용자가 지시한 대로 따르되, 지시가 없으면 플랜 단위 한 번으로 한다. 브랜치 흐름·문서 정합 검사·메시지 파일·PR 병합·밤샘 예외는 `git-harness` 정본을 따른다.
- 엔드포인트 주소를 코드와 문서에 넣지 않는다. 키는 사용자 설정 폴더의 `credentials.jsonc`로만 받고 어디에도 값을 남기지 않는다. 예외: 자동 발견 기본 주소 상수 2종(`crates/snap-core/src/consts/defaults.rs`의 `DEFAULT_OLLAMA_BASE_URL`·`DEFAULT_LMSTUDIO_BASE_URL`)은 결정 19번에 따라 허용한다(사용자 결정 2026-11-28).
- Hugging Face 모델은 용량·라이선스 목록 승인 후에만 받는다.
- 에이전트(M1)를 먼저 완성한다. 판정 모델 작업은 M1 이후, 실제 세션 출력으로만 평가한다.
- 작업마다 논문·자료를 조사해 `docs/RESEARCH.md`(및 단일 작업 문서 `## 리서치 및 설계 근거`)에 기록하고, 적용 위치나 미적용 이유를 남긴다. 링크는 직접 열어 실제로 있는지 확인한 것만 적는다.
- 기획 정본은 `docs/plans/`에 두고, 위임용 상세 작업 문서는 `docs/tasks/`에 둔다. 작업 문서에 참고 논문 절과 세부 작업 절이 채워져 있어야 승인을 요청한다.
- 논문 원문과 번역 전문은 `.local/research/`(git 제외, 플랜별 폴더)에 두고, 공개 문서에는 링크와 요약만 둔다. 번역은 플랜 착수 시점에 채택·채택예정 논문만 순차 번역한다(`eli5-clarity` 문체, 첫머리 300자 요약).
- 프로젝트 전용 스킬 `.agents/skills/open-design-ds`는 하네스 원본에 없는 스킬이다. 하네스 업데이트 시 스킬 폴더 정합 대상에서 제외하고 그대로 둔다(사용자 결정 2026-12-30).

## 서브에이전트 호출 규격 (snap 보충)

실행 방식(순차/병렬·위임 파일 필수 여부·모델 선택)은 선택된 프로파일(`harness/profiles/local.md`·`cloud.md`)과 `delegation-brief` 정본을 따른다. 이 절은 snap 고유 보충만 둔다.

- `AskQuestion` 선택지는 `id`·`label` 객체 배열(문자열 금지). `prompt` 안 큰따옴표는 `\"`, 경로 역슬래시는 `\\`.
- 부모의 직접 허용 작업: `docs` 작성, 게이트 재확인, 실측 조사, 하네스 동기화.
- 위임 프롬프트에는 작업 유형별 오버레이 절 포인터를 한 줄로 넣는다(서브는 해당 절만 읽음):
  - 공통: "파일 삭제 규칙 · 서브 실패 대응 · 리뷰 루프 차단 (snap 보충)" 절.
  - 코드 서브: "개발 규칙" 절.
  - 리뷰 서브: "확인 단위 표" 절.
  - 문서 서브: "문서 규격" 절.
  - 전달하지 않는 것: 커밋 절차·브랜치 규칙·메인 호출 규격(메인 전용).

## 개발 규칙 (Rust·공통)

공통 원칙(SRP·DRY·KISS·YAGNI·100줄 신호·시험 트리 분리·상수/문구 분리)은 `dev-principles`(`leaves/core.md` + 조건부 3잎) 정본을 따른다. 이 절은 snap 고유 경로·더 엄격한 기준만 둔다.

- **크레이트 구성**: `snap-core`(라이브러리, 모든 로직), `snap-cli`(입출력만 맡는 얇은 CLI 실행 파일), `snap-app`(Tauri 데스크톱 앱 셸·코어 Axum 내장).
- **모듈 책임**: `config`, `llm`, `agent`, `tools`, `monitor`, `session`, `context`, `server`(HTTP/WS 전용). 도구는 `Tool` 트레이트 구현 하나당 파일 하나.
- **상수·문구 자리**: 상수는 `crates/snap-core/src/consts/`, 사람 문구는 `crates/snap-core/src/locale/`에 둔다. `locale`은 `locale/ko/`·`locale/en/`로 언어를 나누고 도메인별 파일로 분리하며, 공통 키는 `locale/mod.rs`에 둔다.
- **100줄 트리거(snap 엄격 기준)**: 개발 파일(`.rs`)이 빈 줄 포함 100줄을 넘으면 하위 책임을 먼저 나열하고, 서로 다른 변경 이유가 둘 이상이면 이번 작업에서 즉시 분리한다. 남기는 예외는 세 가지뿐이다: (1) 과도한 분리 금지(순수 forwarding·순수 재수출·함수 1개 전용 파일), (2) 분리 후에도 단일 책임이 100줄 초과(표로 단일 책임 입증 필수), (3) 분리가 제품 동작을 바꾸는 경우(멈추고 승인 요청).
- **타입·로직 분리**: 데이터 타입(필드만 담는 `struct`·`enum`·타입 별칭과 그 inherent/trait 구현)은 파싱·조립·검사 같은 로직 함수와 같은 파일에 두지 않는다.
- **OS별 파일 분리**: OS 고유 코드는 `mod.rs`(선언·`#[cfg]` 재수출 한 줄만, `#[cfg]` 본문 함수 금지) + `unix.rs` + `windows.rs`로 분리한다.
- **폴더·접두 규칙**: 같은 관심사·접두 파일이 둘 이상일 때만 하위 폴더로 묶고(파일명에 접두 중복 금지, 예: `tests/credentials/lookup.rs`), 파일 1개짜리를 폴더로 감싸지 않는다.
- **오류·안전**: 라이브러리는 `thiserror`, 실행 파일만 `anyhow`. 테스트 밖 `unwrap`/`expect` 금지. 비밀 값은 `Debug`에서 가리는 래퍼 타입(`SecretString`)으로 다룬다. 공개 항목 문서 주석은 한국어(`eli5-clarity` 명사형 한 줄)로 쓰며, 코드 주석·독스트링에 결정 번호(`결정 N`·`D73` 등)나 작업 순번(`04-2`·`T1` 등)을 적지 않고 코드의 동작·제약·의도를 바로 이해할 수 있게 작성한다(사용자 지시 2027-01-02).
- **시험**: 모든 기능에 단위 테스트를 두고, 네트워크 경로는 모의 서버 통합 테스트로 확인한다. OS별 실경로 시험은 Windows·Linux 양쪽에서 확인한다.
- **계획 마감 구조 점검(`review-harness` T-FIN 보충)**: 커밋되지 않은 전체 파일(`git status` + 미추적 파일)을 표로 남기며, 위 100줄 트리거·타입-로직 동거·`mod.rs` 본문 `#[cfg]`·과도한 분리·접두 중복·주석 규칙을 함께 확인한다.

### 착수 전 점검 게이트 (세부 기획·유지보수 계획 착수 시 필수, 결정 43)

1. 논문·`docs/RESEARCH.md`·하네스(`harness/HARNESS.md`·오버레이)·`docs/DECISIONS.md`(및 `docs/decisions/` 정본)·관련 `docs/plans/`·`docs/INDEX.md`·`docs/PLAN.md`·선행 규칙 문서를 읽는다.
2. 읽은 결과를 계획 문서(`docs/plans/**/plan.md`)의 `## 착수 전 점검 항목 표` 절 하나에만 남긴다(열: 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호). T-파일 라운드 보고에는 포인터만 둔다.
3. 사용자에게 표를 보이고 확인·결정 번호를 받는다. 표가 비어 있거나 확인·결정 번호가 비어 있으면 승인 요청을 하지 않는다.
4. 이전 결정과 충돌하면 멈추고 승인 요청한다. 새 결정은 `docs/DECISIONS.md`·`docs/decisions/`에, 연구 적용은 `docs/RESEARCH.md`에 함께 남긴다.

### 확인 단위 표 (리뷰 라운드 측정 정본, 결정 42)

라운드마다 아래 순서로 측정하고 로그에 남긴다(미측정=major). 리뷰 위임 시 표를 복사하지 않고 이 절 포인터만 둔다.

| 확인 단위 | 무엇을 확인하는가 | 측정 방법 |
|---|---|---|
| 파일 실재 | 작업 문서가 지정한 산출물 파일이 실제로 있는지 | 경로 목록과 크기 확인 |
| 리뷰 기록 실재 | 이번 라운드 리뷰 기록 파일(`docs/reviews/<기획 순번>/`)과 앞 줄(브랜치·작업 트리) | 파일 경로·크기·앞 줄 확인 |
| 변경 범위 | 작업 문서에 적힌 파일만 바뀌었는지(범위 밖 0건) | `git status --porcelain` |
| 이동 정의 | 코드·주석·시험·모듈 연결을 옮긴 뒤 항목이 1개로 줄었는지 | `rg -l <심볼> crates` 1개 확인 |
| 게이트 3종 | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` 종료 코드 0(Windows·WSL 각 1회) | OS별 종료 코드 로그(주석 전용은 경량 게이트 적용) |
| 게이트 4종·WSL | 커밋 직전·전체 확인에서 `cargo deny check` 포함 4종·WSL 3종 종료 코드 0 | 커밋 직전 종료 코드 로그 |
| 대상 SHA256 | 검증한 파일의 해시 목록 | 로그에 남긴 파일 해시 |
| 시험 수 | `#[test]` 개수가 표와 일치하는지 | 로그에 남긴 개수 |
| 주석·문서 이동 잔여 | 옮긴 자리의 옛 경로·옛 이름 잔여가 없는지 | 변경 파일에서 옮긴 항목 1개 추출 후 `rg -l` 전수 확인 |
| 100줄 트리거 | 100줄 초과 개발 파일의 하위 책임 나열·분리 결과 확인 | 해당 파일 직접 열람 확인 |

- 문서 연쇄 확인 대상: `docs/INDEX.md`, `docs/PLAN.md`, `docs/DECISIONS.md`, `docs/RESEARCH.md`, `docs/plans/**`, `docs/tasks/**`, `harness/PROJECT_RULES.md`, `.cursor/rules/*.mdc`, `AGENTS.md`(마커 바깥 오버레이).

## 병합·OS 양쪽 검증 (snap 보충)

브랜치 흐름(`feature/<작업명>`→`feature/<플랜명>`→`develop`→`main`), 커밋 전 문서 정합 검사, 메시지 `.local/` 선작성·`git commit -F`·휴지통 이동, PR 머지·`merge-base` 확인, SHA/git 상태 미기재는 `git-harness` 정본을 따른다.

- **OS 양쪽 로컬 검증**: Windows와 Linux를 동등 지원한다. 코드(`.rs`·`Cargo.toml`·빌드 설정) 변경 커밋 전에는 현재 OS 로컬 게이트 + WSL(`wsl -d Ubuntu -- bash -lc`) 게이트 3종과 `cargo deny check`(게이트 4종)를 마친다. `.md`만 바꾼 커밋은 게이트를 생략하고 문서 리뷰·문서 연쇄로 확인한다.
- **OS 게이트 순차 실행(동시 실행 금지)**: Windows Rust 게이트 4종과 WSL Ubuntu Rust 게이트 3종을 동시에 실행하면 PC가 멈추므로, 반드시 한 OS 게이트가 완전히 끝난 뒤 다음 OS 게이트를 순차 실행한다(사용자 지시 2027-01-02).
- **CI 매트릭스**: `ubuntu-latest`·`windows-latest` 모두 초록이어야 머지한다.
- **기획·코드 기준 브랜치**: 기획 문서는 `main` 기준, 코드는 `develop`에서 이어간다.

## 파일 삭제 규칙 · 서브 실패 대응 · 리뷰 루프 차단 (snap 보충)

- **파일 삭제**: 휴지통 이동·기록 정본은 `workspace-ops`를 따른다. 파일을 옮기기 전 `mod` 선언·호출 잔여를 직접 확인한다. 저장소 추적 파일도 `.local/trash/`를 쓰며 비밀 값·`.env` 즉석 삭제는 금지다.
- **서브 실패 대응**: 서브는 실패 시 `원인 확인 → 수정 방법 확인 → 재시도 → 다른 방법 재시도`를 반복하며, 멈춤 조건은 HARNESS 5절 2번·더 시도할 방법 없음·동일 지적 2회 미달 세 가지뿐이다. 보고에 원인과 시도 이력을 남긴다.
- **리뷰 루프 차단**: 재리뷰 범위·비대상·주석만 변경 분기 정본은 `review-harness/leaves/review-scope.md`를 따른다. 작업 진행 보고=T-파일 라운드 보고, 리뷰 기록=`docs/reviews/` 기록이다.

## 문서 규격

- 제품 기획 상태 정본은 `docs/PLAN.md`(항목당 한 줄, 2,000자 이하). 계획 번호는 기획 01~10을 유지하며, 유지보수는 `docs/plans/maintenance/<기획>/<하위>/`에 둔다.
- 계획 인계: 닫는 계획 `tasks.md` `## 잔여` → 다음 계획 `plan.md` `## 근거(선행 계획 잔여)` → `docs/PLAN.md`·`docs/INDEX.md` 연결.
- 경로 규칙: `docs/plans/`·`docs/tasks/` 하위는 두 자리 순번 폴더를 쓰며 부모 폴더 이름을 하위에서 되풀이하지 않는다. 하네스 업데이트 문서는 `docs/tasks/update-harness/<번호>-<작업명>/`.
- `plan.md`에는 `## 작업계획`(작업|범위|금지|산출물|검증 명령)과 `## 작업 파일`(파일|작업|상태: 계획/진행/완료/막힘)을 둔다. T-파일이 상태 기준이다.
- T-파일 필드: 목표, 근거, 읽을 파일(`HARNESS.md`·`AGENTS.md`·`PROJECT_RULES.md`·`dev-principles/SKILL.md` 포함), 할 일(체크포인트 포함), 검증, 완료 조건, 상태, 라운드 보고(하나·새 라운드는 갈아엎기).
- `docs/plans/**/tasks.md`는 단계·테스트·DoD, 단계마다 "확인:".
- 리뷰 기록은 `docs/reviews/<기획 순번>/`에 메인이 쓴다(읽기 전용 리뷰 세션 수정 금지). 기록 첫 줄에 리뷰 시점 브랜치·작업 트리를 밝힌다.
- 게이트 기록: 이름, 종료 코드, 로그 경로, 대상 SHA256, 시작·끝 시각.
- `.local/` 허용: `workspace-ops` 경로(`tmp/`·`briefs/`·`trash/`·`research/`) + `logs/`(PASS 후 삭제) + `reports/`(상주). `docs/` 하위 폴더는 `decisions/`·`notes/`·`plans/`·`research/`·`reviews/`·`tasks/`만 쓴다.

## 주석 전용 경량 게이트 · 검사 명령

- **주석 전용 경량 게이트**: `.rs` 주석·독스트링과 `.md`만 바뀌고 실행 문장·시그니처·설정 키·런타임 문자열이 불변이면 `cargo fmt --check`만 돌리고 `diff`로 무변경을 기록한다.
- **게이트 3종**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- **게이트 4종**: 게이트 3종 + `cargo deny check`

## 프론트엔드 개발 규칙 (`ui/src/**`)

- **적용 범위**: `ui/src/**`만. Rust 백엔드와 공유하지 않는다.
- **규칙 적용 방식**: `code-conventions.mdc`·`quality-verification.mdc`는 `alwaysApply: false` + `globs: ui/src/**`로 범위 적용한다(항상 적용이 아님). 따라서 실효 상시 글자 합계는 3,118자로 하네스 상한(5,089자) 안이다. 하네스 계산식은 mdc 파일 전체 합(6,802자)을 세나, 실효 상시 분은 어댑터 mdc 2종만이다(사용자 확인 2026-12-30).
- **코드 작성·품질 검증**: `.cursor/rules/code-conventions.mdc`, `.cursor/rules/quality-verification.mdc`를 따른다(프론트 전용 규칙이 더 엄격하면 우선).
- **UI 패키지·스타일 정본**: 결정 101에 따라 `@kobalte/core` 2.1.2 + Tailwind CSS 유틸을 쓴다(`solid-ui` 미사용). 스타일 참고 예시는 [kobatalab](https://kobatalab.net).
