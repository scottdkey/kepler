// API module for path: /zones/{zone_id}/rate_limits/{rate_limit_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn rate_limits_for_a_zone_get_a_rate_limit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rate_limits/{rate_limit_id}");
    client.get(&url).send().await?.json().await
}

pub async fn rate_limits_for_a_zone_update_a_rate_limit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rate_limits/{rate_limit_id}");
    client.put(&url).send().await?.json().await
}

pub async fn rate_limits_for_a_zone_delete_a_rate_limit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/rate_limits/{rate_limit_id}");
    client.delete(&url).send().await?.json().await
}

