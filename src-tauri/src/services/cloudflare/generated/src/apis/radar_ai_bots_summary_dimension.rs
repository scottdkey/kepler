// API module for path: /radar/ai/bots/summary/{dimension}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_ai_bots_summary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ai/bots/summary/{dimension}");
    client.get(&url).send().await?.json().await
}

