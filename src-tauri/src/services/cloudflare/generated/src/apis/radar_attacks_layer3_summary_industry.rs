// API module for path: /radar/attacks/layer3/summary/industry

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_attacks_layer3_summary_by_industry(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/attacks/layer3/summary/industry");
    client.get(&url).send().await?.json().await
}

