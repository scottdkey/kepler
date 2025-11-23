// API module for path: /zones/{zone_id}/ssl/recommendation

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ssl/_tls_mode_recommendation_ssl/_tls_recommendation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/recommendation");
    client.get(&url).send().await?.json().await
}

