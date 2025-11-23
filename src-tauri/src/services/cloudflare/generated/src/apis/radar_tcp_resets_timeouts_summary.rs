// API module for path: /radar/tcp_resets_timeouts/summary

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_tcp_resets_timeouts_summary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/tcp_resets_timeouts/summary");
    client.get(&url).send().await?.json().await
}

