// API module for path: /zones/{zone_identifier}/analytics/dashboard

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_analytics_(_deprecated)_get_dashboard(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_identifier}/analytics/dashboard");
    client.get(&url).send().await?.json().await
}

