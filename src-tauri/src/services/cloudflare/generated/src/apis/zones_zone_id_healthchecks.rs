// API module for path: /zones/{zone_id}/healthchecks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn health_checks_list_health_checks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/healthchecks");
    client.get(&url).send().await?.json().await
}

pub async fn health_checks_create_health_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/healthchecks");
    client.post(&url).send().await?.json().await
}

