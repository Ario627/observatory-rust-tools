#![allow(unused)]

use anyhow::{Context, Result};
use rumqttc::{AsyncClient, Event, MqttOptions, QoS, Packet};
use std::time::Duration;
use tracing::{error, info, warn};
use crate::config::Config;

const TOPIC: &str = "observatory/hardware/status";
const CLIENT_ID: &str = "rust-tools-subscriber";
const KEEP_ALIVE: u64 = 30;
const RECONNECT_DELAY_SECS: u64 = 5;

pub async fn subscribe(config: &Config) -> Result<()> {
    let (host, port) = parse_mqtt_url(&config.mqtt_url)?;

    let mut mqttoptions = MqttOptions::new(CLIENT_ID, host.clone(), port);
    mqttoptions.set_keep_alive(Duration::from_secs(KEEP_ALIVE));
    mqttoptions.set_clean_session(true);

    info!(host = %host, port = port, "Connecting to MQTT broker...");

    let (client, mut eventloop) = AsyncClient::new(mqttoptions, 10);

    client 
        .subscribe(TOPIC, QoS::AtLeastOnce)
        .await
        .context("Failed to subscribe to topic")?;

    info!(topic = TOPIC, "Subscribed to topic");

    loop {
        match  eventloop.poll().await {
            Ok(Event::Incoming(Packet::Publish(publish))) => {
                let payload = String::from_utf8_lossy(&publish.payload);
                info!(topic = %publish.topic, payload = %payload, "Received message");
            }

            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                info!("Connected to MQTT broker");
            }

            Ok(_) => {}
            Err(e) => {
                warn!(error = %e, "MQTT connection error, attempting to reconnect in {} seconds...", RECONNECT_DELAY_SECS);
                tokio::time::sleep(Duration::from_secs(RECONNECT_DELAY_SECS)).await;
            }
        }
    }

}

fn parse_mqtt_url(url: &str) -> Result<(String, u16)> {
    let without_scheme = url.strip_prefix("mqtt://").unwrap_or(url);

    let parts: Vec<&str> =  without_scheme.split(":").collect();

    let host = parts[0].to_string();
    let port = if parts.len() > 1 {
        parts[1].parse::<u16>().context("Invalid port in MQTT_URL")?
    } else {
        1883
    };

    Ok((host, port))
}

