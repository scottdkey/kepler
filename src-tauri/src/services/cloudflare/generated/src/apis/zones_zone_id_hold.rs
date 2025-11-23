// API module for path: /zones/{zone_id}/hold

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zones_0_hold_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hold");
    client.get(&url).send().await?.json().await
}

pub async fn zones_0_hold_post(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hold");
    client.post(&url).send().await?.json().await
}

pub async fn zones_0_hold_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hold");
    client.delete(&url).send().await?.json().await
}

pub async fn zones_0_hold_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/hold");
    client.patch(&url).send().await?.json().await
}

