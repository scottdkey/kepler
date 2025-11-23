// API module for path: /zones/{zone_id}/purge_cache

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_purge(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/purge_cache");
    client.post(&url).send().await?.json().await
}

