// API module for path: /zones/{zone_id}/acm/custom_trust_store

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_origin_trust_store_list_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/acm/custom_trust_store");
    client.get(&url).send().await?.json().await
}

pub async fn custom_origin_trust_store_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/acm/custom_trust_store");
    client.post(&url).send().await?.json().await
}

