// API module for path: /zones/{zone_id}/acm/custom_trust_store/{custom_origin_trust_store_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_origin_trust_store_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/acm/custom_trust_store/{custom_origin_trust_store_id}");
    client.get(&url).send().await?.json().await
}

pub async fn custom_origin_trust_store_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/acm/custom_trust_store/{custom_origin_trust_store_id}");
    client.delete(&url).send().await?.json().await
}

