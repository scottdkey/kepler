// API module for path: /zones/{zone_id}/ssl/verification

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ssl_verification_ssl_verification_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/verification");
    client.get(&url).send().await?.json().await
}

