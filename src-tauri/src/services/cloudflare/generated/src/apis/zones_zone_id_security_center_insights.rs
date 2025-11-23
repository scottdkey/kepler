// API module for path: /zones/{zone_id}/security-center/insights

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zone_security_center_insights(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/security-center/insights");
    client.get(&url).send().await?.json().await
}

