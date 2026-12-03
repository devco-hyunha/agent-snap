# 03-7 명세와 AC

## 형식

### 트리 종료 모듈(OS별 파일 분리)
- `mod.rs`(public re-export·테스트 진입), `windows.rs`(Windows 구현), `unix.rs`(Linux 구현). `mod.rs`에 `#[cfg]` 본문 함수를 두지 않는다.
- Windows: Job Object를 셸보다 먼저 만든다. 셸을 Job Object에 할당하고, `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`로 닫을 때 트리 전체를 종료한다.
- breakaway 확장(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`·`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`)은 걸지 않는다.
- Linux: 프로세스 그룹에 시그널을 보내 종료한다.

### 종료 트리거
- 명령 중단 요청, 실행 deadline 만료(03-6), 프로그램 종료가 트리거다.
- 종료 요청은 03-6의 `run_command` 결과 상태(중단)와 연결된다.

### 격리과의 구분
- Job Object는 자식 정리로만 쓴다. 실행 격리(AppContainer 등)는 결정 24 보류로 두지 않는다.

## AC
1. 명령 중단 시 자식·손자 프로세스가 테스트에서 남지 않음을 확인한다(플랫폼 가능 범위).
2. Windows는 breakaway 확장을 걸지 않아 이탈 경로가 막힘을 확인한다.
3. OS 고유 코드가 OS별 파일로 분리돼 `mod.rs`에 `#[cfg]` 본문 함수가 없다.
4. 프로그램이 끝날 때 Job Object가 닫혀 트리가 정리됨을 확인한다(핸들 드롭·프로세스 종료 경로).
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 테스트 배치(책임별 파일)
- 트리 종료: 자식·손자를 만드는 짧은 표준 명령으로 중단 후 잔여 확인.
- breakaway: 확장 플래그 미설정 확인.
- 프로그램 종료: Job Object 핸들 닫힘 후 잔여 프로세스 없음 확인.
- 구조: `mod.rs`에 `#[cfg]` 본문 없음 확인.
플랫폼 가능 범위에서 확인하고, Linux는 `setsid`로 새 세션을 만든 자식은 범위 밖으로 표시한다.