// API module for path: /zones/{zone_id}/page_shield/policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_shield_list_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/policies");
    client.get(&url).send().await?.json().await
}

pub async fn page_shield_create_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/policies");
    client.post(&url).send().await?.json().await
}

