// API module for path: /zones/{zone_id}/spectrum/analytics/events/summary

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn spectrum_analytics_(_summary)_get_analytics_summary(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/analytics/events/summary");
    client.get(&url).send().await?.json().await
}

