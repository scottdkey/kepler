// API module for path: /radar/ct/logs/{log_slug}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn radar_get_certificate_log_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/radar/ct/logs/{log_slug}");
    client.get(&url).send().await?.json().await
}

