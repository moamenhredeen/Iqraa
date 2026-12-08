// Release builds are GUI apps: no console window when started from Explorer,
// the Start menu or the installer. Debug builds keep the console for logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod commands;
mod config;
mod db;
mod fetch;
mod keymap;
mod model;
mod opml;
mod shell;
mod ui;

use std::process::ExitCode;

use app::App;
use db::Db;

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "iqraa=info,warn".into()),
        )
        .init();

    // Before touching the database: hand over to a running instance if any.
    if shell::instance::claim() == shell::instance::Claim::Secondary {
        tracing::info!("Iqraa is already running; asked it to show its window");
        return ExitCode::SUCCESS;
    }
    shell::set_app_id();

    // Read once at startup; changes apply after a restart.
    let (config, problems) = config::load();

    let db = match db::prepare_db_path()
        .map_err(|e| e.to_string())
        .and_then(|path| {
            tracing::info!(path = %path.display(), "opening database");
            Db::open(&path).map_err(|e| e.to_string())
        }) {
        Ok(db) => db,
        Err(e) => {
            tracing::error!(error = %e, "could not open local storage");
            eprintln!("Iqraa: could not open local storage: {e}");
            return ExitCode::FAILURE;
        }
    };

    let result = iced::daemon(
        move || App::new(db.clone(), config.clone(), problems.clone()),
        App::update,
        App::view,
    )
    .title(App::title)
    .theme(App::theme)
    .subscription(App::subscription)
    .run();

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!(error = %e, "application error");
            ExitCode::FAILURE
        }
    }
}
