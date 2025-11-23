// API module for path: /zones/{zone_id}/settings/rum

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn web_analytics_get_rum_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/rum");
    client.get(&url).send().await?.json().await
}

pub async fn web_analytics_toggle_rum(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/settings/rum");
    client.patch(&url).send().await?.json().await
}

