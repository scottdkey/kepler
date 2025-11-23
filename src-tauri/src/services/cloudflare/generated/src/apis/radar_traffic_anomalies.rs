// API module for path: /radar/traffic_anomalies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_traffic_anomalies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/traffic_anomalies");
    client.get(&url).send().await?.json().await
}

