// API module for path: /radar/bots/{bot_slug}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_bot_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/bots/{bot_slug}");
    client.get(&url).send().await?.json().await
}

