use std::future::IntoFuture;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    Router,
    routing::{get, post},
};
use czkawka_core::common::config_cache_path::set_config_cache_path;
use tokio::net::TcpListener;
use tower_http::services::{ServeDir, ServeFile};

// musl's allocator is slow under multithreaded load, which hurts image and video scans
#[cfg(target_env = "musl")]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

mod handlers;
mod models;
mod scan;
mod scanners;
mod state;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    set_config_cache_path("Czkawka", "Czkawka");

    let config_dir = dirs::config_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
    let app_config_dir = config_dir.join("czkawka-web");
    let state_path = app_config_dir.join("state.json");

    let mut persistent_state = state::load_state(&state_path);
    for tool in persistent_state.tools.values_mut() {
        // Older versions saved never-scanned tools with an empty status
        if tool.status == "running" || tool.status.is_empty() {
            tool.status = "idle".to_string();
            tool.scan_id = None;
        }
    }
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(6198);

    log::info!("Backend starting on 0.0.0.0:{port}");

    let app_state = Arc::new(models::AppState::new(persistent_state, state_path));
    app_state.save();

    let frontend_build_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/build");

    let app = Router::new()
        .route("/api/health", get(handlers::health::health))
        .route("/api/scan", post(handlers::scan::start_scan))
        .route("/api/scan/{id}", get(handlers::scan::get_scan_status))
        .route("/api/scan/{id}/cancel", post(handlers::scan::cancel_scan))
        .route("/api/state", get(handlers::state::get_state))
        .route(
            "/api/state/directories",
            post(handlers::state::update_directories),
        )
        .route(
            "/api/state/tools/{tool_id}",
            post(handlers::state::update_tool_state),
        )
        .route(
            "/api/state/last-browser-directory",
            post(handlers::state::update_last_browser_directory),
        )
        .route("/api/delete", post(handlers::files::delete_files))
        .route("/api/link", post(handlers::files::link_files))
        .route("/api/fix", post(handlers::fix::fix_files))
        .route("/api/defaults", get(handlers::state::get_defaults))
        .route(
            "/api/browser-directory",
            get(handlers::state::get_browser_directory),
        )
        .route(
            "/api/directories",
            get(handlers::directories::list_directories),
        )
        .route("/api/file", get(handlers::files::serve_file))
        .fallback_service(
            ServeDir::new(&frontend_build_dir)
                .fallback(ServeFile::new(frontend_build_dir.join("index.html"))),
        )
        .with_state(Arc::clone(&app_state));

    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).await.unwrap();
    let server = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal());
    // Open requests like a streaming video preview only get a few seconds to finish
    let drain_deadline = async {
        shutdown_signal().await;
        tokio::time::sleep(Duration::from_secs(3)).await;
    };
    tokio::select! {
        result = server.into_future() => result.unwrap(),
        _ = drain_deadline => log::warn!("Open requests did not finish in time"),
    }

    log::info!("Shutting down");
    if let Err(e) = app_state.save_now() {
        log::error!("Failed to save state on shutdown: {e}");
    }
    // Exit right away instead of waiting for running scans to finish
    std::process::exit(0);
}

async fn shutdown_signal() {
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("listen for SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}
