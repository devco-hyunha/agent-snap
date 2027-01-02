# snap

로컬 LLM용 독립 코딩 에이전트입니다.

<!-- agent-harness:begin -->
## 기획·개발 하네스 핵심 규칙

정본은 `harness/HARNESS.md`입니다. 작업 시작 시 프로파일을 자동 판별하고 첫 응답에 `[profile: cloud]` 또는 `[profile: local]`을 표기합니다(명시 지시·런타임 주입 최우선, 로컬·오픈웨이트는 `local`→`harness/profiles/local.md`, 공식 상용 모델 확인 시 `cloud`→`harness/profiles/cloud.md`, 불명확 시 오버레이 `default_profile` 또는 `local` 폴백).

### 공통 핵심 (전원 필수, HARNESS.md 1·2절)
- 요청·전환 시 `harness-router`로 플레이북·스킬 하나를 고릅니다. 세부 실행 규칙(읽기·병렬·분기·리뷰)은 선택된 프로파일 정본을 따릅니다. 구현 전 `dev-principles/leaves/core.md`·`eli5-clarity`, 커밋·브랜치·PR 전 `git-harness`(`.local/` 메시지 파일 검증·문서 정합 검사) 진입은 필수입니다.
- 사용자 언어·존댓말·쉬운 설명(`eli5-clarity`), 코드 주석은 쉬운 명사형 한 줄(`~다` 서술 금지·제약/수명만 최대 2줄)을 씁니다. 한자·외국어 서술·`U+FFFD` 금지, 코드·경로·명령·식별자·인용은 원문 유지.
- 마커와 `harness/` 정본은 읽기 전용이며, 프로젝트 고유 규칙은 마커 바깥 `## 프로젝트 오버레이`(또는 `harness/PROJECT_RULES.md`)에 둡니다. 더 엄격한 오버레이 자동 우선, 완화는 `[안전 예외 승인: N번]`과 승인 기록(누가·언제·대상·범위·만료) 필수.

### 승인·안전 6원칙 (전원 필수, HARNESS.md 5절)
1. 기획 승인 전 코드를 쓰지 않습니다(작업 문서 생략 기준은 각 프로파일 정본: `harness/profiles/cloud.md` Tier 1·`local.md` Fast-track).
2. 구현 중 멈춤은 새 권한·비가역(파일 삭제 포함, `.local/trash/` 이동 제외)·보안·제품 결과 변경·동일 지적 2회 보정 후 미달뿐입니다. 파일 삭제 시 대상·이유·근거를 설명합니다(`workspace-ops`).
3. 커밋·푸시·병합은 사용자 허락이 필요합니다(작업 문서 전체 PASS 뒤 1회. 밤샘 임시 로컬 브랜치 예외는 `overnight-harness`·`git-harness`, 푸시·병합·기존 브랜치 커밋은 항상 허락).
4. 비밀 값·`.env`를 커밋·로그·보고에 남기지 않습니다.
5. 프로파일이 정한 검증·리뷰 없이 PASS하지 않으며, 리뷰 지적을 근거 없이 임의로 기각하지 않습니다.
6. 미지시 코드·파일과 같은 파일 동시 편집을 금지합니다. 임시 스크립트는 `.local/tmp/`에만 두고 완료 시 휴지통으로 옮깁니다(`workspace-ops`).
<!-- agent-harness:end -->

## 프로젝트 오버레이

- 오버레이 본문: `harness/PROJECT_RULES.md` (하네스 정본은 `harness/HARNESS.md`).
- 하네스 원본: `https://github.com/devco-hyunha/agent-harness`(public 저장소)를 원본으로 쓴다.
