pub mod routes;
pub mod state;

use crate::LoomConfig;
use anyhow::Result;
use std::sync::Arc;

pub async fn serve(config: &LoomConfig, addr: &str) -> Result<()> {
    let app_state = Arc::new(state::AppState::new(config)?);

    let app = routes::create_router(app_state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
