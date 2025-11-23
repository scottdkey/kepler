// API module for path: /zones/{zone_id}/logs/control/retention/flag

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zones_zone_id_logs_control_retention_flag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logs/control/retention/flag");
    client.get(&url).send().await?.json().await
}

pub async fn post_zones_zone_id_logs_control_retention_flag(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logs/control/retention/flag");
    client.post(&url).send().await?.json().await
}

