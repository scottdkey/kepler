// API module for path: /radar/ct/logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_certificate_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ct/logs");
    client.get(&url).send().await?.json().await
}

