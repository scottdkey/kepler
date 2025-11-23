// API module for path: /zones/{zone_id}/spectrum/analytics/events/bytime

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn spectrum_analytics_(_by_time)_get_analytics_by_time(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/spectrum/analytics/events/bytime");
    client.get(&url).send().await?.json().await
}

