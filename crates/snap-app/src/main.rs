//! snap 데스크톱 앱 진입점. Tauri 빌더에 setup을 붙이고 창을 띄움.
//! 점화·서비스 구동은 `setup`이 맡고 여기서는 빌드와 실행만 잇음.

fn main() {
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            snap_app::setup::server_addr,
            snap_app::setup::server_token
        ])
        // setup 계약은 Box<dyn Error>이므로 단계 오류를 여기서boxed로 바꿈.
        .setup(|app| {
            snap_app::setup::ignite_server(app)
                .map_err(|error| -> Box<dyn std::error::Error> { Box::new(error) })
        })
        .build(tauri::generate_context!());
    let Ok(app) = app else {
        eprintln!("앱 빌드 실패");
        std::process::exit(1);
    };
    // 코어 이벤트 루프를 돌림. 종료 이벤트는 기본 동작에 맡김.
    app.run(|_app, _event| {});
}
