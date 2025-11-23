// API module for path: /zones/{zone_id}/filters

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn filters_list_filters(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters");
    client.get(&url).send().await?.json().await
}

pub async fn filters_create_filters(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters");
    client.post(&url).send().await?.json().await
}

pub async fn filters_update_filters(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters");
    client.put(&url).send().await?.json().await
}

pub async fn filters_delete_filters(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/filters");
    client.delete(&url).send().await?.json().await
}

