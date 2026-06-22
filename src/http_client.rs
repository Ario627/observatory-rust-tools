#![allow(unused)]


use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing_subscriber::fmt::format;
use std::time::Duration;
use tracing::{error, info, warn};

use crate::config::{self, Config};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CelestialTarget {
    Iss,
    Satellite,
    Planet,
    Moon,
    Sun,
    Star,
}

impl CelestialTarget {
    fn build_url(&self, base_url: &str, target_id: &str) -> String {
        match self {
            CelestialTarget::Iss => format!("{}/iss", base_url),
            CelestialTarget::Satellite => format!("{}/satellite/{}", base_url, target_id),
            CelestialTarget::Planet
            | CelestialTarget::Moon
            | CelestialTarget::Sun => format!("{}/solar/{}", base_url, target_id),
            CelestialTarget::Star => format!("{}/star/{}", base_url, target_id),
        }
    }
}



#[derive(Debug, Deserialize, Serialize)]
pub struct CelestialResponse {
    pub name: String,
    #[serde(rename = "type")]
    pub target_type: String,
    pub azimuth: f64,
    pub altitude: f64,
    pub distance_km: Option<f64>,
    pub is_visible: bool,
    pub illuminated: Option<bool>,
    pub angular_rate: Option<f64>,
    pub next_aos: Option<String>,
    pub next_los: Option<String>,
    pub pass_duration: Option<f64>,
    pub max_altitude: Option<f64>,
    pub timestamp: String,
}

pub async fn fetch_celestial(
    base_url: &str,
    target: CelestialTarget,
    target_id: &str,
) -> Result<CelestialResponse> {
    let url = target.build_url(base_url, target_id);
    info!(url = %url, "Fetching celestial data");

    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .context("Failed to build HTTP client")?;

    let response = client
        .get(&url)
        .send()
        .await
        .context("Failed to send HTTP request")?;

    if !response.status().is_success() {
        let status = response.status();
        error!(status = %status, url = %url, "HTTP request failed");
        bail!("HTTP error {}: {}", status, url);
    }

    let body = response
        .json::<CelestialResponse>()
        .await
        .context("Failed to parse JSON response")?;

    Ok(body)
}

pub fn print_response(resp: &CelestialResponse) {
    println!("\n=== Celestial Data: {} ===", resp.name);
    println!("Type:        {}", resp.target_type);
    println!("Azimuth:     {:.2}°", resp.azimuth);
    println!("Altitude:    {:.2}°", resp.altitude);
    println!("Visible:     {}", resp.is_visible);

    if let Some(dist) = resp.distance_km {
        println!("Distance:    {:.2} km", dist);
    }
    if let Some(illum) = resp.illuminated {
        println!("Illuminated: {}", illum);
    }
    if let Some(rate) = resp.angular_rate {
        println!("Ang. Rate:   {:.4} °/s", rate);
    }
    if let Some(aos) = &resp.next_aos {
        println!("Next AOS:    {}", aos);
    }
    if let Some(los) = &resp.next_los {
        println!("Next LOS:    {}", los);
    }

    println!("Timestamp:   {}", resp.timestamp);
    println!("{}", "-".repeat(35));
}

pub async fn run_demo(config: &Config) -> Result<()> {
    let targets: Vec<(CelestialTarget, &str, &str)> = vec![
        (CelestialTarget::Iss,       "iss",      ""),
        (CelestialTarget::Planet,    "planet",   "mars"),
        (CelestialTarget::Moon,      "moon",     "moon"),
        (CelestialTarget::Sun,       "sun",      "sun"),
        (CelestialTarget::Satellite, "satellite","25544"),
    ];

    info!("Starting HTTP client demo with {} targets", targets.len());

    for (target, label, id) in &targets {
        let displayy = if id.is_empty() {
            format!("{}", label)
        } else {
            format!("{}/{}", label, id)
        };

        match fetch_celestial(&config.astro_server_url, *target, id).await {
            Ok(resp) => print_response(&resp),
            Err(e) => error!(
                target = %displayy,
                error = %e,
                "Failed to fetch celestial data"
            ),
        }

        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    Ok(())
}