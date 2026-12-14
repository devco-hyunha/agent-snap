# 결정 70 설정 폴더 위치 우선순위 (정본)

- 상태: 확정 (04-1 착수 전에 사용자가 결정, 2026-12-12)
- 요약 인덱스: [docs/DECISIONS.md](../DECISIONS.md) 70번 행
- 이 문서가 해당 결정의 상세 정본. DECISIONS.md에는 요약과 링크만 둔다.
- 변경: 사용자 승인 후 이 파일과 DECISIONS 요약을 함께 고친다. 서브에이전트 임의 재해석 금지.

## 결정

- 결정: 설정 폴더 위치는 **환경 변수 우선**으로 정한다. `SNAP_CONFIG_DIR`이 있으면 그 경로를 쓰고, 없으면 OS별 기본 경로(유닉스 `$XDG_CONFIG_HOME` → `$HOME/.config`, Windows `%APPDATA%`)를 쓴다.
- 결정: 이번 범위에는 CLI 플래그로 설정 폴더를 지정하는 창구를 두지 않는다.

## 근거

- 근거: 02-2 기획이 "설정 폴더 위치를 환경 변수로 바꿀 수 있는 우선순위"를 범위 밖으로 두고 04-1에 넘겼다(`docs/plans/04-cli-session-context.md`의 02-2 잔여 이관 절). 2026-12-12 사용자가 "환경 변수 우선"을 선택했다.
- 관행 근거(직접 열어 확인):
  - 유닉스: XDG 기본 명세(Basic Directory Specification)는 `$XDG_CONFIG_HOME`이 설정 파일 기본 디렉터리를 정하고, 설정되지 않았거나 비어 있으면 `$HOME/.config`를 쓴다고 정한다. 즉 "환경 변수로 위치를 정하고 미설정 시 기본으로 되돌아간다"는 구조 자체가 명세 구조다.
  - Windows: `FOLDERID_RoamingAppData`의 기본 경로가 `%APPDATA%`이고, Known Folder는 폴더를 다른 위치로 재지정할 수 있다고 문서돼 있다. 환경에 따라 위치를 바꾸는 것이 허용되는 구조다.
  - 도구별 오버라이드 변수(`SNAP_CONFIG_DIR` 같은 형태)는 두 명세가 금지하지 않는 도구 관행이다.
- 대안 기각: "CLI 플래그 우선"은 테스트·다중 설정에 유리하지만 표면적이 넓고, 필요 시점에 새 결정으로 연다. "환경 변수만"은 플래그를 뺀 같은 형태이므로 이 결정이 그 범위다.
- 적용 자리: `crates/snap-core/src/config/paths.rs`의 경로 해석(결정 8·22에서 정리한 `config_dir_in` 자리)이 이 우선순위 해석을 맡는다.
- 조사 원문: `.local/research/2026-12-12-04-plan-research-web2.md`(질문 8).

## 다시 볼 점

- 다시 볼 점: CLI 플래그(`--config-dir`)로 설정 폴더를 지정하는 창구가 필요해지면 그때 새 결정으로 연다. 자격 파일 경로(`config/credentials/read.rs`의 `credentials_path`)가 같은 우선순위를 따라야 하는지는 04-1 착수 시 함께 확인한다.
