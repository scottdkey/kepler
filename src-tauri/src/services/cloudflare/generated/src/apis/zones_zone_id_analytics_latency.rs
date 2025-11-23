// API module for path: /zones/{zone_id}/analytics/latency

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn argo_analytics_for_zone_argo_analytics_for_a_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/analytics/latency");
    client.get(&url).send().await?.json().await
}

