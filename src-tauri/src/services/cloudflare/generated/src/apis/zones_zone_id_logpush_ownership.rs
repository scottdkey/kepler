// API module for path: /zones/{zone_id}/logpush/ownership

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_zones_zone_id_logpush_ownership(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logpush/ownership");
    client.post(&url).send().await?.json().await
}

