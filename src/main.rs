mod app;
mod db;
mod fetch;
mod model;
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

    let result = iced::daemon(move || App::new(db.clone()), App::update, App::view)
        .title(App::title)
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
