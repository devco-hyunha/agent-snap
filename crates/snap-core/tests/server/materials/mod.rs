//! 리스너 점화 시험 재료. 점화 결과와 임시 설정 폴더만 둠.

use std::future::IntoFuture;
use std::net::TcpListener as StdTcpListener;
use std::path::PathBuf;
use std::sync::Arc;

use snap_core::config::ServerSettings;
use snap_core::config::config_from_str;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::listener::BindError;
use snap_core::server::listener::BindSettings;
use snap_core::server::listener::ServerService;
use snap_core::server::listener::TlsSettings;
use snap_core::server::listener::TokenPolicy;
use snap_core::server::listener::start;

/// 점화한 서버. 런타임이 살아 있는 동안 라우트가 받음.
pub struct ListenerFixture {
    /// 점화한 서버 주소(포트 포함).
    pub addr: String,

    /// HTTPS로 뜨는지.
    pub https: bool,

    /// 실행 중 쌓인 실시간 이벤트 자리.
    pub live: Arc<snap_core::server::stream::LiveBoard>,

    /// 점화에 쓴 런타임(드롭으로 끝냄).
    runtime: tokio::runtime::Runtime,
}

/// 임시 설정 폴더. 드롭으로 지워짐.
pub struct ConfigDir {
    /// 임시 폴더를 들고 있는 값.
    #[allow(dead_code)]
    _temp: tempfile::TempDir,

    /// 설정 폴더 경로.
    dir: PathBuf,
}

/// 설정대로 점화하고 서비스를 백그라운드에서 구동함.
/// 소스는 런타임 안에서 열어야 하므로 점화도 같은 런타임에서 함. 프로젝트 폴더·승인 창구는 라우트 재료로 함께 넘김.
#[allow(clippy::expect_used)]
pub fn ignite(
    settings: &ServerSettings,
    token: &TokenPolicy,
    tls: Option<&TlsSettings>,
    project: &std::path::Path,
    board: &Arc<ApprovalBoard>,
) -> ListenerFixture {
    ignite_with_config_dir(
        settings,
        token,
        tls,
        project,
        std::path::Path::new("."),
        board,
    )
}

/// 지정한 설정 폴더(`config_dir`)를 사용해 점화.
#[allow(clippy::expect_used)]
pub fn ignite_with_config_dir(
    settings: &ServerSettings,
    token: &TokenPolicy,
    tls: Option<&TlsSettings>,
    project: &std::path::Path,
    config_dir: &std::path::Path,
    board: &Arc<ApprovalBoard>,
) -> ListenerFixture {
    let runtime = tokio::runtime::Runtime::new().expect("test creates runtime");
    let live = Arc::new(snap_core::server::stream::LiveBoard::new());
    let interrupts = Arc::new(snap_core::server::session::InterruptBoard::new());
    let queues = Arc::new(snap_core::server::session::QueueBoard::new());
    let server = runtime
        .block_on(start(&BindSettings {
            settings,
            token,
            tls,
            project,
            board,
            config: &Arc::new(test_config()),
            config_dir,
            live: &live,
            interrupts: &interrupts,
            queues: &queues,
        }))
        .expect("test ignites listener");
    let addr = server.local_addr.clone();
    let https = server.https;
    // 서비스는 Future가 아니라 IntoFuture이므로 먼저 Future로 바꾼 뒤 띄움.
    match server.service {
        ServerService::Http(service) => {
            runtime.spawn(service.into_future());
        }
        ServerService::Https(service) => {
            runtime.spawn(service.into_future());
        }
    }
    ListenerFixture {
        addr,
        https,
        live,
        runtime,
    }
}

/// 빈 임시 설정 폴더.
#[allow(clippy::expect_used)]
pub fn config_dir() -> ConfigDir {
    let temp = tempfile::tempdir().expect("test creates temp dir");
    let dir = temp.path().to_path_buf();
    ConfigDir { _temp: temp, dir }
}

impl ConfigDir {
    /// 설정 폴더 경로.
    #[must_use]
    pub fn path(&self) -> &std::path::Path {
        &self.dir
    }

    /// 자격 파일을 써 넣음.
    #[allow(clippy::expect_used)]
    pub fn write_credentials(&self, text: &str) {
        std::fs::write(self.dir.join("credentials.jsonc"), text)
            .expect("test writes credentials file");
    }
}

/// 빈 포트 하나를 구함. 즉시 닫아 점화에 넘김(경합은 드물어 허용).
#[allow(clippy::expect_used)]
pub fn free_port() -> u16 {
    let listener = StdTcpListener::bind("127.0.0.1:0").expect("test finds a free port");
    listener.local_addr().expect("test reads port").port()
}

/// 외부 바인딩 설정(켜기 켬). 외부 판정용 주소를 인자로 받아 하드코딩을 피함.
#[must_use]
pub fn external_settings(port: u16, bind_address: &str) -> ServerSettings {
    ServerSettings {
        bind_address: bind_address.to_owned(),
        port,
        allow_external: true,
        ..ServerSettings::default()
    }
}

/// 외부 바인딩 판정용 주소 상수. 시험 점화에서 설정 값으로 씀.
pub const EXTERNAL_BIND_ADDRESS: &str = "0.0.0.0";

/// 루프백 기본 설정(포트만 바꿈).
#[must_use]
pub fn loopback_settings(port: u16) -> ServerSettings {
    ServerSettings {
        port,
        ..ServerSettings::default()
    }
}

/// 토큰 없는 정책.
#[must_use]
pub fn empty_token() -> TokenPolicy {
    TokenPolicy::with_token(snap_core::config::SecretString::new(String::new()))
}

/// 토큰 있는 정책.
#[must_use]
pub fn fixed_token(value: &str) -> TokenPolicy {
    TokenPolicy::with_token(snap_core::config::SecretString::new(value.to_owned()))
}

/// 점화 실패 종류 확인용. 성공한 서버는 서비스가 움직이므로 바로 버림.
#[allow(clippy::expect_used)]
pub fn start_error(
    settings: &ServerSettings,
    token: &TokenPolicy,
    tls: Option<&TlsSettings>,
) -> Result<(), BindError> {
    let runtime = tokio::runtime::Runtime::new().expect("test creates runtime");
    let board = Arc::new(ApprovalBoard::new());
    let live = Arc::new(snap_core::server::stream::LiveBoard::new());
    let interrupts = Arc::new(snap_core::server::session::InterruptBoard::new());
    let queues = Arc::new(snap_core::server::session::QueueBoard::new());
    runtime
        .block_on(start(&BindSettings {
            settings,
            token,
            tls,
            project: std::path::Path::new("."),
            board: &board,
            config: &Arc::new(test_config()),
            config_dir: std::path::Path::new("."),
            live: &live,
            interrupts: &interrupts,
            queues: &queues,
        }))
        .map(|_| ())
}

/// 빈 시험 설정.
#[allow(clippy::expect_used)]
pub fn test_config() -> snap_core::config::Config {
    config_from_str("{}", std::path::Path::new("snap.jsonc")).expect("test config parses")
}
