// API module for path: /radar/http/summary/{dimension}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_http_summary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/http/summary/{dimension}");
    client.get(&url).send().await?.json().await
}

