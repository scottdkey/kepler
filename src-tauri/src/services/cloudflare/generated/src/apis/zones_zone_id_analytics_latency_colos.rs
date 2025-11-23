// API module for path: /zones/{zone_id}/analytics/latency/colos

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn argo_analytics_for_geolocation_argo_analytics_for_a_zone_at_different_po_ps(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/analytics/latency/colos");
    client.get(&url).send().await?.json().await
}

