// API module for path: /zones/{zone_id}/cloud_connector/rules

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cloud_connector_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cloud_connector/rules");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cloud_conenctor_rules_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cloud_connector/rules");
    client.put(&url).send().await?.json().await
}

