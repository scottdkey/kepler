// API module for path: /zones/{zone_id}/leaked-credential-checks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_product_api_leaked_credentials_get_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks");
    client.get(&url).send().await?.json().await
}

pub async fn waf_product_api_leaked_credentials_set_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks");
    client.post(&url).send().await?.json().await
}

