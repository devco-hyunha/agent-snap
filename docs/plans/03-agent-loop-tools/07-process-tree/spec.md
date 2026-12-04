# 03-7 명세와 AC

## 형식

### 트리 종료 모듈(OS별 파일 분리)
- `mod.rs`(public re-export·테스트 진입), `windows.rs`(Windows 구현), `unix.rs`(Linux 구현). `mod.rs`에 `#[cfg]` 본문 함수를 두지 않는다.
- 타입 정의는 로직 함수와 별도 파일로 둔다: Windows는 `job.rs`(`Job` 핸들 타입), Linux는 `group.rs`(`ProcessGroup` 타입). `mod.rs`는 OS별로 `Tree` 한 이름으로 재수출한다.
- Windows: Job Object를 셸보다 먼저 만든다. 셸을 Job Object에 할당하고, `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`로 닫을 때 트리 전체를 종료한다.
- breakaway 확장(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`·`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`)은 걸지 않는다.
- Linux: 프로세스 그룹에 시그널을 보내 종료한다.

### 스폰 결과 묶음(`Spawned`)
- `spawn_command`는 `Child`만 돌려주지 않고, Job Object 핸들(Windows)·프로세스 그룹 식별자(Linux)를 함께 담는 `Spawned`를 돌려준다. Job Object 핸들이 스폰 결과와 같은 수명을 갖게 하기 위한 것이다.
- `Spawned`는 Job Object 핸들을 소유하고, 드롭하면 핸들을 닫아 트리가 정리된다(AC 4). 핸들 닫기는 한 곳에서만 하고, 같은 드롭 흐름에서 두 번 닫지 않는다. 닫기는 OS별 트리 타입(`Job`·`ProcessGroup`)의 드롭 한곳에서만 하며, `Spawned`는 닫기를 부르지 않는다.
- Linux는 드롭에서 그룹 시그널을 보내지 않는다. 셸을 거둔 뒤에는 그 pid가 다른 프로세스에 재사용될 수 있어, 재사용된 번호에 시그널을 보내면 남의 프로세스가 죽는다. 그룹 시그널은 셸이 자식으로 살아 pid를 보존하는 구간(기한 초과·중단)에서만 보낸다.
- 할당은 셸을 스폰한 직후에 한다(정지·재개 방식은 쓰지 않는다). 정지·재개가 필요한 백그라운드 전환은 03-9에서 다룬다.
- `PipedStreams::take`·`collect_output`은 `Child` 대신 `Spawned`를 받는다. 기한 초과·중단 지점에서 `Spawned`의 트리 종료를 부른다.
- 트리 종료 호출은 결과를 검사한다. 종료 실패는 `SpawnError`로 밝히고, 도구는 그 경우 종료 실패 문구로 알린다. Linux는 그룹이 이미 비어 종료할 하위가 없는 경우(`ESRCH`)를 종료 성공으로 본다.
- 호출부는 `tools/run_command/mod.rs`의 2곳만 바뀐다.

### 종료 트리거
- 명령 중단 요청, 실행 deadline 만료(03-6), 프로그램 종료가 트리거다.
- 종료 요청은 03-6의 `run_command` 결과 상태(중단)와 연결된다.

### 격리과의 구분
- Job Object는 자식 정리로만 쓴다. 실행 격리(AppContainer 등)는 결정 24 보류로 두지 않는다.

## AC
1. 명령 중단 시 자식·손자 프로세스가 테스트에서 남지 않음을 확인한다(플랫폼 가능 범위).
2. Windows는 breakaway 확장을 걸지 않아 이탈 경로가 막힘을 확인한다.
3. OS 고유 코드가 OS별 파일로 분리돼 `mod.rs`에 `#[cfg]` 본문 함수가 없다.
4. 프로그램이 끝날 때 Job Object가 닫혀 트리가 정리됨을 확인한다(핸들 드롭·프로세스 종료 경로). Linux의 프로그램 종료 정리는 이번 범위 밖이다(잔여: 03-9에서 `PR_SET_PDEATHSIG`와 함께 설계).
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.
6. `unsafe`는 Job Object 핸들 파일과 Linux 시그널 파일에서만 모듈 단위로 허용하고, 그 밖의 코드에는 `unsafe_code = "forbid"`를 유지함을 확인한다(결정 44).

## 테스트 배치(책임별 파일)
- 트리 종료: 자식·손자를 만드는 짧은 표준 명령으로 중단 후 잔여 확인.
- breakaway: 확장 플래그 미설정 확인.
- 프로그램 종료: Job Object 핸들 닫힘 후 잔여 프로세스 없음 확인.
- 구조: `mod.rs`에 `#[cfg]` 본문 없음 확인.
플랫폼 가능 범위에서 확인하고, Linux는 `setsid`로 새 세션을 만든 자식은 범위 밖으로 표시한다.