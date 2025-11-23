// API module for path: /zones/{zone_id}/security-center/insights/{issue_id}/dismiss

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn archive_zone_security_center_insight(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/security-center/insights/{issue_id}/dismiss");
    client.put(&url).send().await?.json().await
}

