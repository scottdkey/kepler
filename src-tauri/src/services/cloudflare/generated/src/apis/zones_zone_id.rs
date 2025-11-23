// API module for path: /zones/{zone_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zones_0_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zones_0_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn zones_0_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}");
    client.patch(&url).send().await?.json().await
}

