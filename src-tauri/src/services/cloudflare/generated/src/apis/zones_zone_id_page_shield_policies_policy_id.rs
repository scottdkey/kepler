// API module for path: /zones/{zone_id}/page_shield/policies/{policy_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_shield_get_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/policies/{policy_id}");
    client.get(&url).send().await?.json().await
}

pub async fn page_shield_update_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/policies/{policy_id}");
    client.put(&url).send().await?.json().await
}

pub async fn page_shield_delete_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/policies/{policy_id}");
    client.delete(&url).send().await?.json().await
}

