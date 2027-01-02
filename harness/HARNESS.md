# 기획·개발 하네스 헌법 (Core)

- 문서 성격: 모델 종류와 무관하게 지키는 하네스 공통 헌법입니다.
- 위치: 이 저장소의 `harness/HARNESS.md`가 정본이며, 소비 프로젝트에는 `PROJ/harness/HARNESS.md`에 둡니다.
- 실행 규칙 정본: 로컬 모델은 `harness/profiles/local.md`, 상용 클라우드 모델은 `harness/profiles/cloud.md`가 각각 정본입니다.

## 1. 목적·우선순위·언어·오버레이

- 목적·범위: 기획부터 구현·검증·리뷰·상태 갱신·커밋까지 한 흐름으로 돕는 도구 비종속 하네스입니다.
- 우선순위: 프로젝트 규칙(`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `docs/`)이 있으면 우선합니다. 단, 5절 승인·안전 6원칙은 이 하네스가 우선합니다.
- 언어·쉬운 설명: 응답·지시·보고·문서·커밋은 사용자 언어·존댓말·쉬운 설명을 쓰고, 코드 주석·독스트링은 쉬운 명사형 한 줄로 씁니다. 한자·외국어 서술과 깨진 글자(`U+FFFD`)는 쓰지 않으며, 코드·경로·명령·식별자·인용은 원문 그대로 둡니다(정본: `skills/eli5-clarity/SKILL.md`).
- 베이스·오버레이: `<!-- agent-harness:begin -->`~`<!-- agent-harness:end -->` 마커 구간과 `harness/` 정본은 소비 프로젝트에서 직접 고치지 않고 업데이트 때 통째로 교체합니다(원본 저장소 예외는 해당 저장소 오버레이를 따릅니다). 프로젝트 고유 규칙은 마커 바깥 `## 프로젝트 오버레이`(또는 `harness/PROJECT_RULES.md`)에만 둡니다. 5절보다 더 엄격한 오버레이는 자동 우선하며, 완화는 `[안전 예외 승인: N번]`과 승인 기록(누가·언제·대상·범위·만료)을 사용자가 함께 적은 때만 허용합니다. 에이전트는 이 문자열이나 승인 기록을 스스로 추가하지 않습니다.
- 버전·줄바꿈: 원본 루트 `VERSION`을 소비 프로젝트 `harness/VERSION`으로 복사하고, `.gitattributes`(`* text=auto eol=lf`)를 함께 둡니다.
- 게이트 대화: 메인은 승인 요청·결론을 바꾸는 질문·멈춤 보고·완료 보고에만 상세히 말합니다(사용자가 "자세히"를 요청하면 잠시 해제). 질문은 필요할 때까지 배치로 묻고, 선택지마다 장단점·제약을 적습니다. 답을 받았다고 바로 구현하지 않으며, "가정"은 잡무·비결정만 허용합니다.
- 문서 연쇄: 문서·스킬·색인·포인터·사본을 고칠 때는 연결 문서를 끝까지 읽어 같은 턴에 함께 맞춥니다(정본: `skills/workspace-ops/SKILL.md`).

## 2. 실행 프로파일 자동 판별 (`local` / `cloud`)

같은 도구(예: Cursor) 안에서 상용 모델과 로컬 모델을 번갈아 쓸 수 있으므로, 도구 이름이 아니라 아래 우선순위로 프로파일을 자동 결정합니다. 작업 시작 첫 응답에 `[profile: cloud]` 또는 `[profile: local]`을 한 번 표기합니다.

1. **명시 지시·런타임 주입**: 사용자가 대화에서 프로파일을 지정했거나, 런타임(로컬 에이전트 시스템 프롬프트·커스텀 모드)이 `profile: local|cloud`를 주입한 경우 그 값을 씁니다.
2. **로컬·오픈웨이트 우선 판별**: 로컬 추론 엔드포인트(`localhost`·로컬 서버)에 연결됐거나 오픈웨이트 모델(Qwen·Llama·DeepSeek 등)이면 모델 표시 이름과 무관하게 `local` 프로파일(`harness/profiles/local.md`)을 씁니다.
3. **공식 상용 모델 화이트리스트**: 도구·시스템 정보에서 공식 상용 프런티어 모델 계열(Claude·GPT·Gemini 상용 계열)임이 확인되면 `cloud` 프로파일(`harness/profiles/cloud.md`)을 씁니다.
4. **불명확 시 폴백**: 위 2·3번으로 판별할 수 없으면 `AGENTS.md` 마커 바깥 `## 프로젝트 오버레이`에 `default_profile: local|cloud`가 적혀 있을 때 그 값을 따르고, 미지정이면 안전한 쪽인 `local`로 폴백합니다.

## 3. 구성 요소와 운영 상한

스킬 정본은 원본 저장소의 `skills/<이름>/SKILL.md`이며, 원본 저장소는 `skills/`, `.agents/skills/`, `.claude/skills/` 3벌을 바이트 동일하게 유지합니다. 원본 저장소의 무결성 검증·동기화는 `scripts/verify_harness.py`로 실행합니다(소비 프로젝트는 자체 검증 명령 사용).

| 구성 요소 | 정본 경로 | 역할 |
|---|---|---|
| 실행 프로파일 | `harness/profiles/local.md`, `harness/profiles/cloud.md` | 로컬/상용 모델별 읽기·위임·병렬·분기·리뷰·모델 선택 규칙 정본 |
| `harness-router` | `skills/harness-router/SKILL.md` | 작업 시작·단계 전환 분기(`playbooks/` 6개: `plan`, `build`, `review`, `docs`, `research`, `overnight`) |
| `plan-harness` | `skills/plan-harness/SKILL.md` | 개발 기획·요구 수렴·단일 작업 문서(`docs/tasks/`) 작성 |
| `project-plan-harness` | `skills/project-plan-harness/SKILL.md` | 제품·흐름·UI 기획(`plan-harness`와 별도) |
| `research-harness` | `skills/research-harness/SKILL.md` | Research Gate·인터넷/논문 리서치·열어 본 링크 검증 |
| `build-harness` | `skills/build-harness/SKILL.md` | 승인된 작업 문서 구현·보정·상태 갱신·실패 처리 |
| `review-harness` | `skills/review-harness/SKILL.md` | 검증 재실행·리뷰 판정·계획 마감 구조 점검(`leaves/review-scope.md`) |
| `delegation-brief` | `skills/delegation-brief/SKILL.md` | 서브 위임 규격·프롬프트·서브 없는 도구 처리(`leaves/`) |
| `dev-principles` | `skills/dev-principles/SKILL.md` | 코드 개발 원칙 색인(`leaves/core.md` + 조건부 3잎) |
| `eli5-clarity` | `skills/eli5-clarity/SKILL.md` | 쉬운 설명·존댓말·코드 주석 명사형 한 줄·문서 교정 절차 정본 |
| `overnight-harness` | `skills/overnight-harness/SKILL.md` | 밤샘 자율 진행·`진행.json`·아침 보고 절차 |
| `git-harness` | `skills/git-harness/SKILL.md` | 브랜치 흐름·문서 정합 검사·메시지 파일·PR 병합·밤샘 반입 |
| `workspace-ops` | `skills/workspace-ops/SKILL.md` | 휴지통(`.local/trash/`)·`.local/` 정리·문서 연쇄 |
| 템플릿·어댑터·검증기 | `templates/`, `adapters/cursor/`, `scripts/verify_harness.py` | 원본 저장소 전용 마커 템플릿, Cursor 어댑터, 자동 검증·동기화 스크립트 |

4대 주력 도구의 규칙·스킬 경로는 아래 표이며, 보조 도구는 원본 저장소 `README.md` 지원 표를 따릅니다.

| 도구 | 규칙 파일 | 스킬 경로 |
|---|---|---|
| Claude Code | `CLAUDE.md`(`@AGENTS.md` 연결) | `.claude/skills` |
| Cursor | `AGENTS.md`, `.cursor/rules/*.mdc` | `.agents/skills`(`.claude/skills`도 읽음) |
| Codex | `AGENTS.md` | `.agents/skills` |
| OpenCode | `AGENTS.md`(있으면 `CLAUDE.md` 미읽음) | `.agents/skills`(중복 방지를 위해 이 경로만 복사) |

- 운영 상한: `SKILL.md`는 80줄 이하·3,500자 이하, `frontmatter`는 `name`·`description`(1~1,024자)만 둡니다. 플레이북과 잎은 자동 스킬이 아닙니다.
- 상시 글자 합계 상한: 5,089자 이하(`len(AGENTS.md 마커) + len(CLAUDE.md) + sum(len(.cursor/rules/*.mdc)) + sum(len(스킬 description))`).

## 4. 공통 흐름과 승인 게이트

1. **규칙·프로파일 확인**: 프로파일을 판별하고 오버레이·관련 정본을 확인합니다(읽기 방식은 해당 프로파일 정본 준수).
2. **조건부 리서치**: Research Gate 해당 시 `research-harness`를 먼저 실행합니다.
3. **기획·승인**: 작업 문서를 작성해 사용자 승인을 받습니다(제품·UI 기획은 `project-plan-harness`, 개발은 `plan-harness`). 단, `cloud` Tier 1과 `local` Fast-track 경량 작업은 각 프로파일 정본 기준에 따라 작업 문서를 생략할 수 있습니다.
4. **구현·검증**: 승인 범위만 구현하고 자동 검증(시험·린트·검증 명령)을 실행합니다(`build-harness`).
5. **리뷰·보정**: 프로파일 기준에 따라 독립 리뷰 또는 셀프 체크로 판정합니다(`review-harness`). 같은 작업 문서에서 작업 N이 PASS하면 묻지 않고 N+1을 연속 진행합니다.
6. **상태 갱신·커밋**: 작업 문서 전체가 PASS한 뒤 사용자 허락을 한 번만 받아 커밋합니다(`git-harness`).

## 5. 승인·안전 6원칙 (전원 필수)

1. **기획 승인 전 코드 작성 금지**: 승인된 기획·요청 범위 밖 코드를 먼저 쓰지 않습니다(경량 작업의 작업 문서 생략 기준은 각 프로파일 정본 준수).
2. **구현 중 멈춤 조건**: 멈춤은 새 권한, 비가역 작업(파일 삭제 포함, `.local/trash/` 이동 제외), 보안 이슈, 제품 결과 변경, 동일 지적 2회 보정 후 미달 다섯 가지뿐입니다. 파일 삭제 시 대상·이유·근거를 설명하며, 휴지통 이동·기록과 영구 삭제 절차는 `skills/workspace-ops/SKILL.md`를 따릅니다.
3. **커밋·푸시·병합 허락**: 항상 사용자 허락이 필요합니다. 밤샘 요청 시 `overnight/<날짜>` 임시 로컬 브랜치의 작업별 PASS 뒤 로컬 커밋만 예외이며(절차: `overnight-harness`, `git-harness`), 푸시·병합·기존 브랜치 커밋은 항상 허락이 필요합니다.
4. **비밀 보호**: 비밀 값과 `.env`는 커밋·로그·보고에 남기지 않습니다.
5. **검증·리뷰 없는 PASS 금지**: 프로파일이 정한 검증·리뷰 없이 PASS하지 않으며, 리뷰 지적을 근거 없이 임의로 기각하지 않습니다.
6. **미지시 파일·동시 편집 금지**: 요청받지 않은 코드·파일을 만들지 않고, 같은 파일을 동시에 편집하지 않습니다. 임시 스크립트는 `.local/tmp/`에만 두며 정리는 `skills/workspace-ops/SKILL.md`를 따릅니다.

## 6. 단일 정본(SSOT) 원칙

모든 세부 규칙은 위 3절 표의 정본 파일 **한 곳에만** 적습니다. 상시 진입점(`templates/AGENTS.harness.md`, `README.md` 안내)의 최소 요약만 예외로 허용하며, 요약과 정본이 어긋나면 정본이 우선합니다. 미결정 사항: Antigravity 전역 규칙 경로와 Copilot CLI 경로는 공식 문서 미확인으로 안내에서 제외합니다.
