// API module for path: /radar/attacks/layer3/summary/duration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer3_summary_by_duration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer3/summary/duration");
    client.get(&url).send().await?.json().await
}

