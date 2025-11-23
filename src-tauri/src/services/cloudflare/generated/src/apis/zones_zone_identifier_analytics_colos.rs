// API module for path: /zones/{zone_identifier}/analytics/colos

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_analytics_(_deprecated)_get_analytics_by_co_locations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_identifier}/analytics/colos");
    client.get(&url).send().await?.json().await
}

