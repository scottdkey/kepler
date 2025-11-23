// API module for path: /radar/attacks/layer3/top/attacks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer3_top_attacks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer3/top/attacks");
    client.get(&url).send().await?.json().await
}

