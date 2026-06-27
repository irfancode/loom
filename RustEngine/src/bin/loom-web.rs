use clap::Parser;
use loom_engine::web;
use loom_engine::{init, LoomConfig};
use std::path::PathBuf;

/// Loom Web GUI — web-based productivity workspace
#[derive(Parser)]
#[command(name = "loom-web", version, about = "Web-based productivity workspace")]
struct Cli {
    #[arg(short, long, default_value = ".loom")]
    data_dir: PathBuf,

    #[arg(short, long, default_value = "8080")]
    port: u16,

    #[arg(short = 'H', long)]
    host: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let config = LoomConfig {
        data_dir: cli.data_dir,
        ..Default::default()
    };

    init(config.clone())?;

    let host = cli.host.unwrap_or_else(|| "127.0.0.1".to_string());
    let addr = format!("{host}:{}", cli.port);

    println!("🌐 Loom Web GUI");
    println!("   Server: http://{addr}");
    println!("   Data:   {:?}", config.data_dir);
    println!("   Press Ctrl+C to stop");

    web::serve(&config, &addr).await?;

    Ok(())
}
