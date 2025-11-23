// API module for path: /zones/{zone_id}/filters/{filter_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn filters_get_a_filter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters/{filter_id}");
    client.get(&url).send().await?.json().await
}

pub async fn filters_update_a_filter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters/{filter_id}");
    client.put(&url).send().await?.json().await
}

pub async fn filters_delete_a_filter(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters/{filter_id}");
    client.delete(&url).send().await?.json().await
}

