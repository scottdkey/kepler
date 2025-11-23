// API module for path: /radar/bots/summary/{dimension}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bots_summary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bots/summary/{dimension}");
    client.get(&url).send().await?.json().await
}

