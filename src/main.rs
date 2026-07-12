mod api;
mod app;
mod config;
mod domain;
mod error;
mod scanner;
mod security;

use std::error::Error;

use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{app::build_router, config::AppConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "trust_scope_scanner=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();
    let address = config.address();
    let app = build_router(&config)?;
    let listener = TcpListener::bind(&address).await?;

    info!("trust-scope scanner listening on {}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
