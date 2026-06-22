#![allow(unused)]

use anyhow::{Context, Result};

use crate::config;

#[derive(Debug, Clone)]
pub struct  Config {
    pub mqtt_url: String,
    pub astro_server_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let mqtt_url = std::env::var("MQTT_URL")
            .unwrap_or_else(|_| "mqtt://localhost:1883".to_string());

        let astro_server_url = std::env::var("ASTRO_SERVICE_URL")
            .context("ASTRO_SERVICE_URL not set and not default provided")?;

        let asto_service_url = astro_server_url.trim_end_matches('/').to_string();

        Ok(Config {
            mqtt_url,
            astro_server_url,
        })
    }
}