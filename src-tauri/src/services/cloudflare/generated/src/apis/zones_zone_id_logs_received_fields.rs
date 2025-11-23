// API module for path: /zones/{zone_id}/logs/received/fields

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_zones_zone_id_logs_received_fields(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/logs/received/fields");
    client.get(&url).send().await?.json().await
}

