// API module for path: /zones/{zone_id}/custom_certificates/prioritize

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_ssl_for_a_zone_re_prioritize_ssl_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_certificates/prioritize");
    client.put(&url).send().await?.json().await
}

