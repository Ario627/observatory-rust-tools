mod config;
mod trajectory;
mod mqtt_subscriber;
mod http_client;

use anyhow::Result;
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    info!("=== Observatory Rust Tools ===");
    info!("Loading configuration...");

    let config = config::Config::from_env()?;
    info!(mqtt_url = %config.mqtt_url, astro_server_url = %config.astro_server_url, "Configuration loaded");

    info!("[1/3] ");
    trajectory::run_demo();

    info!("[2/3] HTTP Client Demo");
    if let Err(e) = http_client::run_demo(&config).await {
        error!(error = %e, "HTTP client demo failed");
    }

    info!("[3/3 MQTT Subscriber Demo]");
    let mqtt_handle = tokio::spawn(async move {
        mqtt_subscriber::subscribe(&config).await
    });

    tokio::select! {
        result = mqtt_handle => {
            match result {
                Ok(Ok(())) => info!("MQTT subscriber stopped normally"),
                Ok(Err(e)) => error!(error = %e, "MQTT subscriber failed"),
                Err(e) => error!(error = %e, "MQTT subscriber task panicked"),
            }
        }

        _ = tokio::signal::ctrl_c() => {
            info!("Ctrl+C received, shutting down...");
        }
    }

    info!("Observatory Rust Tools exiting");
    Ok(())

}