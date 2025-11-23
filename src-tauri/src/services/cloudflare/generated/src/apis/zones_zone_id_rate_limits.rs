// API module for path: /zones/{zone_id}/rate_limits

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn rate_limits_for_a_zone_list_rate_limits(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rate_limits");
    client.get(&url).send().await?.json().await
}

pub async fn rate_limits_for_a_zone_create_a_rate_limit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rate_limits");
    client.post(&url).send().await?.json().await
}

