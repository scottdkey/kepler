// API module for path: /zones/{zone_id}/spectrum/analytics/aggregate/current

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn spectrum_aggregate_analytics_get_current_aggregated_analytics(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/analytics/aggregate/current");
    client.get(&url).send().await?.json().await
}

