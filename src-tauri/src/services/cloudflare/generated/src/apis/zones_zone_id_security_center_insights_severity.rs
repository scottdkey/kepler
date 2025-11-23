// API module for path: /zones/{zone_id}/security-center/insights/severity

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zone_security_center_insight_counts_by_severity(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/security-center/insights/severity");
    client.get(&url).send().await?.json().await
}

