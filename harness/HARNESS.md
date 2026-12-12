# 기획·개발 하네스 설계 기록

- 문서 성격: 사람이 읽고 판단하기 위한 하네스 헌법이자 설계 정본입니다.
- 상태: 운영 중입니다. 미결정 사항은 10절에 모읍니다.
- 위치: 이 저장소의 `harness/HARNESS.md`가 정본이며, 소비 프로젝트에는 `PROJ/harness/HARNESS.md`에 둡니다.

## 1. 목적과 범위

- 목적·범위: 기획부터 구현·리뷰·상태 갱신·커밋까지 한 흐름으로 돕는 도구 비종속 하네스입니다.
- 우선순위: 프로젝트 규칙(`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `docs/`)이 있으면 우선합니다. 단, 5절 승인·안전 규칙은 이 하네스가 우선합니다(충돌 해소는 아래 베이스·오버레이와 5절을 따릅니다).
- 언어·쉬운 설명: 응답·서브 지시·보고·문서·커밋은 사용자 언어·존댓말·쉬운 설명(`eli5-clarity`)을 쓰고, 코드 주석·독스트링은 쉬운 명사형 한 줄로 씁니다. 한자·외국어 서술과 깨진 글자(`U+FFFD`)는 쓰지 않으며, 코드·경로·명령·식별자·인용은 원문 그대로 둡니다.
- 언어 상세: `skills/eli5-clarity/SKILL.md`를 따릅니다(한국어 "시험" 용어 정의는 `skills/dev-principles/SKILL.md`).
- 베이스·오버레이: `<!-- agent-harness:begin -->`~`<!-- agent-harness:end -->` 마커 구간과 `harness/HARNESS.md`는 소비 프로젝트에서 직접 고치지 않고 업데이트 때 통째로 교체합니다(원본 저장소 예외는 해당 저장소 오버레이를 따릅니다). 프로젝트 고유 규칙과 예외는 `AGENTS.md` 마커 바깥 `## 프로젝트 오버레이` 절 한 곳에만 둡니다(분량이 크면 `docs/PROJECT_RULES.md` 링크 한 줄). 5절보다 더 엄격한 오버레이는 자동 우선하며, 완화하는 오버레이는 `[안전 예외 승인: N번]`을 명시한 때만 허용합니다. 이 문자열은 단독으로 완화하지 않습니다. 승인한 사람·날짜·대상 번호·적용 범위·만료 조건이 같은 오버레이에 함께 있어야 하고, 에이전트는 이 문자열이나 승인 기록을 스스로 추가하지 않습니다. 버전 추적은 원본 저장소 루트의 `VERSION`(원본 저장소에는 `harness/VERSION` 없음)을 소비 프로젝트의 `harness/VERSION`으로 복사해 두고, 줄바꿈 통일은 `.gitattributes`(`* text=auto eol=lf`)를 함께 둡니다.
- 게이트 대화: 메인은 승인 요청·결론을 바꾸는 질문·멈춤 조건 보고·작업 완료 보고에만 상세히 말하며, 서브 실행 중에는 출력하지 않습니다(예외는 멈춤 보고·승인 요청·완료 보고뿐. 사용자가 "자세히"를 요청하면 잠시 해제). 질문은 필요할 때까지 배치로 이어서 묻습니다(배치 개수는 끝 조건 아님, 선택지 개수 제한 없음, 비개발자도 고를 수 있게 작성). 질문 전에 선택지의 기획 적합성·보안·라이선스·품질·편익성과 누락된 선택지를 검토하고, 제시할 때 장단점·제약을 함께 적습니다. 규칙이 이미 정한 당연한 진행(리뷰 지적 보정·연속 작업 등)은 묻지 않고 진행합니다(5절 2번 멈춤 조건은 예외). 답을 받았다고 바로 구현하지 않으며, "가정"은 잡무·비결정만 허용합니다.
- 문서 연쇄: 문서·스킬·색인·포인터·사본을 고칠 때는 정본과 연결 문서를 끝까지 읽고 추가·수정·삭제를 같은 턴(불가피할 때만 같은 작업 번호·다음 턴 전 즉시 후속)에 마칩니다. 보고에 반영 경로 목록을 남기며, 한쪽만 고치고 PASS하지 않습니다(상세: `skills/workspace-ops/SKILL.md`).
- 주석만 변경 분기: 주석·독스트링만 바뀌고 동작·계약이 불변인 변경의 리뷰 분기는 `skills/review-harness/leaves/review-scope.md`를 따릅니다(`.md`만 변경은 문서 연쇄+문서 리뷰 대상).

## 2. 구성 요소

스킬 정본은 이 저장소의 `skills/<이름>/SKILL.md`이며, `skills/`, `.agents/skills/`, `.claude/skills/` 3벌을 바이트 동일하게 유지합니다. 요청이 오면 `harness-router`로 플레이북 하나만 골라 읽고(강제 Read ≤4), 동시에 둘 이상 서브를 열지 않습니다(순차 허용).

| 구성 요소 | 정본 경로 | 역할 |
|---|---|---|
| `harness-router` | `skills/harness-router/SKILL.md` | 작업 시작·단계 전환 사전 확인과 플레이북 분기(`playbooks/` 8개: `plan`, `build`, `review`, `docs`, `research`, `fast-track`, `install-sync`, `overnight`) |
| `plan-harness` | `skills/plan-harness/SKILL.md` | 개발 기획·요구 수렴·단일 작업 문서 작성 |
| `project-plan-harness` | `skills/project-plan-harness/SKILL.md` | 제품·요구·흐름·UI 기획(`plan-harness`와 별도) |
| `build-harness` | `skills/build-harness/SKILL.md` | 승인된 작업 문서 구현·보정·실패 처리 절차 |
| `dev-principles` | `skills/dev-principles/SKILL.md` | 코드 개발 원칙 색인(잎 `leaves/` 11개) |
| `review-harness` | `skills/review-harness/SKILL.md` | 독립 리뷰·목적 적합성·판정(`leaves/review-scope.md`) |
| `structure-check-harness` | `skills/structure-check-harness/SKILL.md` | 계획 마지막 구조 점검 실행(구조·기획-구현 정합성·파일-문서 일치) |
| `delegation-brief` | `skills/delegation-brief/SKILL.md` | 위임 파일·프롬프트 규격(`leaves/brief-template.md`, `leaves/no-subagent.md`) |
| `eli5-clarity` | `skills/eli5-clarity/SKILL.md` | 글을 쓸 때 늘 지키는 쉬운 설명·존댓말·코드 주석 명사형 한 줄 규칙 정본 |
| `proofread-harness` | `skills/proofread-harness/SKILL.md` | 이미 쓴 문서·스킬·보고 문장을 요청받아 고치는 교정 절차(맞춤법·어투·용어, 쉬운 설명 기준은 `eli5-clarity`) |
| `overnight-harness` | `skills/overnight-harness/SKILL.md` | 밤샘 자율 진행 원칙·시작 조건·아침 절차 |
| `research-harness` | `skills/research-harness/SKILL.md` | Research Gate·인터넷/논문 리서치·링크 열람 검증 |
| `git-harness` | `skills/git-harness/SKILL.md` | 플랜 1브랜치·1커밋·메시지 파일 검증·밤샘 반입 |
| `workspace-ops` | `skills/workspace-ops/SKILL.md` | 휴지통(`.local/trash/`)·`.local/` 정리·문서 연쇄·정본 전체 읽기 |
| 핵심 규칙 블록 | `templates/AGENTS.harness.md` | 상시 최소 핵심 블록(`AGENTS.md` 마커 구간과 바이트 동일) |
| Cursor 어댑터 | `adapters/cursor/` | `agent-harness.mdc`·`tool-call.mdc`(`.cursor/rules/` 복사), `permissions.example.json`(참고용·복사 대상 아님) |
| 줄바꿈·문서 골격 | `.gitattributes`, `docs/` | `* text=auto eol=lf` 줄바꿈 통일, `docs/`는 빈 골격(`.gitkeep`만) |

4대 주력 도구의 규칙·스킬 경로는 아래 표이며, `README.md` 지원 표는 이 표를 따릅니다. 그 밖의 도구(Gemini CLI, Antigravity, GitHub Copilot)는 `README.md` 지원 표를 따릅니다.

| 도구 | 규칙 파일 | 스킬 경로 | 서브에이전트 |
|---|---|---|---|
| Claude Code | `CLAUDE.md`(`@AGENTS.md` 연결) | `.claude/skills` | 서브에이전트를 열 수 있고 모델 단계를 지정합니다. |
| Cursor | `AGENTS.md`, `.cursor/rules/*.mdc` | `.agents/skills`(`.claude/skills`도 읽음) | 서브 작업 도구로 서브에이전트를 열 수 있고 모델을 지정합니다. |
| Codex | `AGENTS.md` | `.agents/skills` | 도구가 지원하는 방식을 쓰며, 없으면 `skills/delegation-brief/leaves/no-subagent.md`를 따릅니다. |
| OpenCode | `AGENTS.md`(있으면 `CLAUDE.md` 미읽음) | `.agents/skills`(중복 방지를 위해 이 경로만 복사) | 도구가 지원하는 방식을 쓰며, 없으면 `skills/delegation-brief/leaves/no-subagent.md`를 따릅니다. |

- 운영 상한: 스킬(`SKILL.md`)은 80줄 이하·3,500자 이하를 지키며 `frontmatter`는 `name`·`description`(1~1,024자)만 둡니다. 플레이북(`playbooks/*.md`)과 잎(`leaves/*.md`)은 자동 스킬이 아닙니다. 자동 스킬은 도구가 `description`을 보고 스스로 불러오는 `SKILL.md`이고, 플레이북과 잎은 스킬이나 플레이북이 가리킬 때만 읽는 파일입니다.
- 상시 글자 합계 상한: 5,089자 이하를 유지합니다. 공식 계산식은 `len(AGENTS.md 마커 블록) + len(CLAUDE.md) + sum(len(.cursor/rules/*.mdc)) + sum(len(각 스킬 description))`입니다(UTF-8 문자 수 기준, `.cursor/rules/*.mdc` 2개와 `skills/*/SKILL.md` 14개 `description` 값 합산). 소비 프로젝트 오버레이는 계산식에 포함하지 않습니다.

## 3. 흐름

1. 규칙·오버레이 확인: `AGENTS.md`의 `## 프로젝트 오버레이`, `docs/PROJECT_RULES.md`, 로컬 `docs/INDEX.md`(원격 미포함)를 읽습니다.
2. 조건부 리서치(Research Gate): 해당 조건이면 리서치를 먼저 수행합니다(`skills/research-harness/SKILL.md`).
3. 요구 수렴: 제품·흐름·UI 기획은 `project-plan-harness`, 개발 작업 문서는 `plan-harness`를 씁니다.
4. 작업 문서 작성: 단일 작업 문서에 범위·금지 사항·산출물·검증 명령·AC를 정리합니다.
5. 사용자 승인: 작업 문서를 사용자가 승인합니다(5절 1번).
6. 작업별 구현: 작업마다 구현 서브에 위임해 구현·검증(인라인 명령, 필요 시 임시 스크립트)·지정 잎 확인을 마칩니다.
7. 독립 리뷰 세션: 구현 맥락 없는 새 읽기 전용 세션이 검증 재실행·산출물 확인·리뷰·지정 잎 확인을 함께 수행합니다.
8. 보정과 재리뷰: 지적을 고치고 다시 리뷰합니다(범위: `skills/review-harness/leaves/review-scope.md`).
9. 상태 갱신: 작업 문서를 현재 상태로 갱신합니다.
10. 커밋: 작업 문서의 모든 작업이 리뷰 PASS한 뒤 사용자 허락을 한 번만 받아 커밋합니다. 작업 하나가 PASS할 때마다 커밋 허락을 묻지 않고 다음 작업으로 갑니다("연속 진행"). 밤샘 임시 로컬 브랜치 예외는 5절 3번, 절차는 `skills/git-harness/SKILL.md`입니다.

### 세션별 역할과 포인터

- 공통(전원): 1절 언어·쉬운 설명, 오버레이, 5절 6원칙을 지킵니다.
- 부모(메인): 판단 정본(하네스·오버레이·기획/작업 문서·해당 플레이북/스킬)을 직접 읽고 기획·승인·방향·위임·보고를 맡습니다. 작업 문서는 메인이 직접 작성할 수 있고 대량·반복 기록은 서브에 맡길 수 있습니다. 하네스 원본 저장소의 정본·스킬·마커 수정은 크기와 상관없이 구현 서브에 위임해 독립 리뷰를 받으며 Fast-track을 쓰지 않습니다(소비 프로젝트의 설치·업데이트는 Fast-track). 서브 요약만으로 승인·방향을 정하지 않으며, 잡음 절약(대량 검색·긴 로그·리서치)만 서브에 맡깁니다.
- 연속 진행: 승인된 같은 작업 문서에서 작업 N이 리뷰 PASS면 묻지 않고 즉시 N+1을 위임합니다. 멈춤은 5절 2번·문서 전체 완료 후 커밋 허락(5절 3번 밤샘 예외 적용 시 임시 브랜치 로컬 커밋 후 계속)·사람 전용 AC·사용자 명시 중단뿐입니다.
- 자식(구현·보정 / 독립 리뷰 서브): 위임 파일과 지정 규칙·잎을 먼저 읽고 지정 범위만 수행해 검증(인라인 명령, 필요 시 임시 스크립트)과 지정 잎 확인(목록+각 1줄)을 보고합니다. 리뷰 서브는 읽기 전용이며 구현 맥락 없이 검증을 재실행합니다.
- 절차 포인터: Research Gate는 `skills/research-harness/SKILL.md`, 소규모 Fast-track은 `skills/harness-router/playbooks/fast-track.md`, 위임 파일·프롬프트 규격·서브 없는 도구 절차는 `skills/delegation-brief/SKILL.md`와 하위 `leaves/`, 구현 실패 처리·진행 표시는 `skills/build-harness/SKILL.md`를 따릅니다.

## 4. 승인 게이트

- 기획 단계: Research Gate 조건(`skills/research-harness/SKILL.md` "실행 조건" 세 가지)에 해당하면 `## 리서치 및 설계 근거`를 채운 뒤 승인을 요청하며, 승인 후 구현에 들어갑니다.
- 구현 단계: 작업 문서 승인은 구현 허락이지 위임·독립 리뷰 생략 허락이 아닙니다. 5절 2번 멈춤 조건이 아니면 묻지 않고 같은 작업 문서의 다음 작업으로 이어 갑니다. 다음 작업 문서로 갈 때만 새 승인을 받습니다.
- 리뷰 단계: PASS 또는 미달은 독립 리뷰 세션이 판정합니다(Fast-track만 메인 셀프 체크).
- 커밋 단계: 작업 문서 전체가 PASS한 뒤 사용자 허락을 받아 커밋합니다(묻는 때는 3절 10단계). 단, 밤샘 요청의 임시 로컬 브랜치 작업별 커밋은 5절 3번 예외를 따르며, 푸시·병합·기존 브랜치 커밋은 항상 사용자 허락이 필요합니다(절차: `skills/git-harness/SKILL.md`).

## 5. 승인·안전 규칙

1. 기획 승인 전에는 코드를 쓰지 않습니다.
2. 구현 중에는 멈추지 않습니다. 멈추는 조건은 다음 다섯 가지뿐입니다.
   - 새 권한이 필요할 때
   - 비가역 작업(파일 삭제 포함, 아래 휴지통 이동 제외)일 때
   - 보안에 관련될 때
   - 제품 결과를 바꿔야 할 때
   - 같은 지적으로 보정을 2회 한 뒤에도 미달일 때
   - 파일 삭제 설명 규칙(전원): 파일 삭제 요청·수행·보고 시 해당 파일이 무엇인지, 삭제 이유와 근거가 무엇인지 반드시 설명합니다.
   - 휴지통 이동 정의(모든 작업 공통): 작업 대상 파일만 `.local/trash/`로 옮길 수 있으며, 복구 가능하므로 비가역·파일 삭제·멈춤 조건이 아닙니다. 별도 승인 없이 이동하고 `.local/trash/README.md`에 기록합니다. 영구 삭제(휴지통 비우기)만 사용자가 요청할 때 수행하며, 그 요청이 곧 확인입니다(상세: `skills/workspace-ops/SKILL.md`).
3. 커밋·푸시·병합은 사용자 허락이 필요합니다.
   - 밤샘 예외: 사용자가 밤샘 자율 진행을 요청하면, `overnight/<날짜>`(`_2`·`_3` 포함) 임시 로컬 브랜치에서 작업별 독립 리뷰 PASS 뒤 로컬 커밋하는 허락이 포함된 것으로 봅니다(작업 문서가 허용한 시작 전 변경분의 첫 커밋 1회만 예외 허용). 첫 커밋을 허용할 때 시작 전 `git status` 목록을 작업 문서에 파일 단위로 적고, 그 목록만 명시적으로 스테이징합니다(`git add -A` 금지). 목록 밖 변경이 생기면 첫 커밋을 보류하고 아침 보고에 올립니다.
   - 푸시·병합·기존 브랜치 커밋은 밤샘 중에도 항상 사용자 허락이 필요합니다.
   - 그 밖의 완화는 프로젝트 오버레이에 `[안전 예외 승인: 3번]`을 명시한 때만 허용합니다. 이 문자열은 단독으로 완화하지 않습니다. 승인 기록(누가·언제·대상·범위·만료)이 같은 오버레이에 있어야 하고, 에이전트는 이 문자열이나 승인 기록을 스스로 추가하지 않습니다.
4. 비밀 값과 `.env`는 커밋하지 않으며 로그에도 남기지 않습니다.
5. 리뷰 없이 PASS 처리하지 않습니다. 표준 작업은 독립 리뷰 세션이, 소규모 Fast-track(`playbooks/fast-track.md`)은 메인 셀프 체크가 판정합니다. 메인은 리뷰 지적을 임의로 기각하지 않으며, 반박·기각이 필요하면 근거를 사용자에게 보고합니다.
6. 요청받지 않은 코드·미지시 파일을 만들지 않습니다. 검증·작업에 필요한 임시 스크립트는 `.local/tmp/`에만 만듭니다. 작업 문서(`docs/tasks/`) 전체가 `done`이 될 때까지 남기고 재사용하며, 같은 목적의 스크립트는 새로 만들지 않고 고쳐서 다시 씁니다. 작업 문서 완료 때 한꺼번에 휴지통으로 옮기고 기록합니다(`workspace-ops`). 짧은 검증은 인라인 명령을 씁니다. 기준은 세 가지입니다: 한 번에 실행되고(`python -I -c`, `node -e`, `pwsh -c` 등), 종료 코드로 결과를 내며, 파일 쓰기를 하지 않습니다. 같은 파일을 동시에 편집하지 않습니다. 문서의 코드 샘플은 요청된 때만 간결하게 담습니다.

충돌 해소: 1절과 같이 더 엄격한 오버레이가 자동 우선하며, 완화는 `[안전 예외 승인: N번]`을 명시한 때만 허용합니다(선언이 없으면 5절 우선). 이 문자열은 단독으로 완화하지 않습니다.

## 6. 요청 규격

단일 작업 문서(`docs/tasks/<순번>-<작업명>.md`), 위임 파일(`.local/briefs/`), 프롬프트 500자 이하·하드스톱 3줄·읽었음 증명·폴백·호출 직전 점검·브리프 출력·보고 형식의 정본은 `skills/delegation-brief/SKILL.md`와 `skills/delegation-brief/leaves/brief-template.md`입니다.

## 7. 리뷰 규격

구현 맥락 없는 새 읽기 전용 세션이 검증 재실행·산출물 확인·체크리스트·목적 적합성 점검을 함께 수행합니다. 심각도(`critical`·`major`·`minor`)와 무관하게 지적이 하나라도 있으면 미달, 지적 0건만 PASS입니다. 좌표는 경로·식별자·원문 인용으로 적고 줄 번호는 쓰지 않습니다. 보안 `critical`은 5절 2번에 따라 멈추고 보고합니다. 상세 정본은 `skills/review-harness/SKILL.md`와 `skills/review-harness/leaves/review-scope.md`입니다.

## 8. 모델 선택

서브에이전트의 모델과 추론 강도(effort, 모델이 얼마나 깊게 생각할지 정하는 값)는 호출할 때마다 사용자에게 묻지 않고 메인이 아래 순서로 고릅니다. 모델 이름 예시는 이 절의 표에만 둡니다.

1. 모델 시작점: 단순 조회·파일 찾기·로그 확인·결과 정리는 가벼운 모델, 그 밖의 일은 표준 모델에서 시작합니다.
2. 추론 강도: 고른 모델의 가장 낮은 추론 강도부터 검토합니다. 그 강도로 하기 어렵다고 판단하면 한 단계 올려 다시 검토합니다.
3. 모델 올리기: 지금 모델로 하기 어렵다고 판단하면(강도를 올려도 어려운 때 포함) 한 단계 위 모델로 바꾸고, 그 모델의 가장 낮은 추론 강도부터 다시 검토합니다.
4. 미지원: 도구가 모델이나 추론 강도 지정을 지원하지 않으면 기본값을 씁니다. 강도 단계 이름(예: `low`·`medium`·`high`)은 도구와 모델마다 다르므로 도구가 받는 값을 씁니다.

| 단계 | 용도 | Claude 예시 | GPT 예시 | Gemini 예시 | 그 밖의 도구 |
|---|---|---|---|---|---|
| 가벼운 모델 | 단순 조회·파일 찾기·로그 확인·결과 정리 | `haiku` | `luna` | `hydrogen` | 각 도구의 가벼운 모델 |
| 표준 모델 | 구현·디버깅·리서치·일반 설계 판단 | `sonnet` | `terra` | `neon` | 각 도구의 표준 모델 |
| 강한 모델 | 어려운 설계 판단·복잡한 통합 리뷰 | `opus` | `sol` | `carbon` | 각 도구의 상위 모델 |

- Claude 예시는 Claude Code 별칭입니다. 도구가 보여 주는 모델 목록이 이 표보다 우선합니다.

## 9. 리뷰 범위와 Fast-track

표준 작업은 크기로 나누지 않고 모두 구현 서브→독립 리뷰 2단계를 따릅니다. 소규모 Fast-track의 조건·절차·금지 경계 정본은 `skills/harness-router/playbooks/fast-track.md`, 재리뷰 범위·비대상·재리뷰 금지·확인 단위 표 정본은 `skills/review-harness/leaves/review-scope.md`입니다.

## 10. 결정·미결정 사항

- 미결정: Antigravity 전역 규칙 경로와 Copilot CLI 경로는 공식 문서 미확인으로 안내에서 제외합니다.
- 결정: 이 저장소가 하네스 정본이며, 소비 프로젝트에는 필요한 파일을 복사해 씁니다. 파일 단위 단일 책임·한곳=폴더 응집·100줄 분리 신호·시험 전용 트리 분리의 정본은 `skills/dev-principles/SKILL.md`와 `leaves/solid.md`·`leaves/separation.md`·`leaves/testing.md`입니다.
- 결정: Cursor 어댑터 `agent-harness.mdc`는 `AGENTS.md` 마커를 가리키는 짧은 브리지만 두며, 스킬 전체를 상시 규칙(mdc)으로 만들지 않습니다.
