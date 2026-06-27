pub mod search;
pub mod storage;
pub mod markdown;
pub mod crdt;
pub mod ai;
pub mod ffi;

#[cfg(feature = "tui")]
pub mod tui;
#[cfg(feature = "web")]
pub mod web;



use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct LoomConfig {
    pub data_dir: PathBuf,
    pub workspace_name: String,
}

impl Default for LoomConfig {
    fn default() -> Self {
        Self {
            data_dir: dirs_data_dir().unwrap_or_else(|| {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                PathBuf::from(home).join(".loom")
            }),
            workspace_name: "Default".to_string(),
        }
    }
}

fn dirs_data_dir() -> Option<PathBuf> {
    std::env::var("LOOM_DATA_DIR")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            let home = std::env::var("HOME").ok()?;
            Some(PathBuf::from(home).join(".loom"))
        })
}

pub fn init(config: LoomConfig) -> Result<()> {
    std::fs::create_dir_all(&config.data_dir)?;
    std::fs::create_dir_all(config.data_dir.join("pages"))?;
    std::fs::create_dir_all(config.data_dir.join("databases"))?;
    std::fs::create_dir_all(config.data_dir.join("assets"))?;
    storage::init_database(&config.data_dir)?;
    log::info!("Loom initialized at {:?}", config.data_dir);
    Ok(())
}
