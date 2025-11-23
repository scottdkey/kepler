// API module for path: /zones/{zone_id}/dns_analytics/report

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dns_analytics_table(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/dns_analytics/report");
    client.get(&url).send().await?.json().await
}

