use clap::Parser;
use loom_engine::tui;
use loom_engine::{init, storage, LoomConfig};
use std::path::PathBuf;

/// Loom TUI — terminal productivity workspace
#[derive(Parser)]
#[command(name = "loom-tui", version, about = "Terminal productivity workspace")]
struct Cli {
    #[arg(short, long, default_value = ".loom")]
    data_dir: PathBuf,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let config = LoomConfig {
        data_dir: cli.data_dir,
        ..Default::default()
    };

    init(config.clone())?;
    let store = storage::Storage::open(&config.data_dir)?;

    let mut app = tui::app::App::new(store);
    app.run().await?;

    Ok(())
}
