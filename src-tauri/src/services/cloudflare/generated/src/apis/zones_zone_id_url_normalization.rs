// API module for path: /zones/{zone_id}/url_normalization

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getUrlNormalization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/url_normalization");
    client.get(&url).send().await?.json().await
}

pub async fn updateUrlNormalization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/url_normalization");
    client.put(&url).send().await?.json().await
}

pub async fn deleteUrlNormalization(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/url_normalization");
    client.delete(&url).send().await?.json().await
}

