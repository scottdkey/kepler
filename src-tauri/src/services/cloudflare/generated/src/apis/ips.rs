// API module for path: /ips

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn cloudflare_ips_cloudflare_ip_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/ips");
    client.get(&url).send().await?.json().await
}

