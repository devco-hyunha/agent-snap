//! `server` 진입 제품 경로. 설정을 읽고 리스너를 점화한 뒤 구동이 끝날 때까지 기다림.
//! 점화 재료 조립은 `server_ignite`가 맡고, 여기서는 런타임·구동·종료까지만 잇음.

use std::future::IntoFuture;
use std::process;

use snap_core::config::config_dir;
use snap_core::config::read_config;
use snap_core::locale::run::SERVER_CONFIG_FAILED;
use snap_core::locale::run::SERVER_RUNTIME_BUILD_FAILED;
use snap_core::locale::run::SERVER_STARTED;

/// `server` 진입. 설정으로 리스너를 켜고 라우트 5종이 뜨게 한 뒤,
/// 서비스 구동이 끝날 때까지 기다림. 점화 실패는 종료 코드 1.
pub fn run_server() {
    let config_dir = config_dir();
    let config = match read_config(&config_dir) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("{SERVER_CONFIG_FAILED}: {}", config_dir.display());
            process::exit(1);
        }
    };
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        eprintln!("{SERVER_RUNTIME_BUILD_FAILED}");
        process::exit(1);
    };
    // 점화와 구동을 같은 런타임에서 진행함(리스너 소스 소유권 규칙).
    let config = std::sync::Arc::new(config);
    let result = runtime.block_on(async {
        let ignited = super::server_ignite::ignite(&super::server_ignite::IgniteInput {
            config: std::sync::Arc::clone(&config),
            config_dir: &config_dir,
            project: &std::path::PathBuf::from("."),
        })
        .await?;
        // 주소·전송 방식만 밝힘. 토큰 값은 어디에도 내지 않음.
        println!("{SERVER_STARTED}: {} ({})", ignited.addr, ignited.https);
        // 서비스는 `IntoFuture`이라 먼저 Future로 바꿔 구동함(감쌈은 `ServerService` 정본).
        // `live`는 구동이 끝날 때까지 들고 있어야 라우트가 쓰는 자리가 살아 있음.
        let _live = ignited.live;
        ignited.service.into_future().await;
        Ok::<(), snap_core::server::listener::BindError>(())
    });
    if let Err(error) = result {
        eprintln!("{error}");
        process::exit(1);
    }
}
