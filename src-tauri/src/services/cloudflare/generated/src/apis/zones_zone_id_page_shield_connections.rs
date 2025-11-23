// API module for path: /zones/{zone_id}/page_shield/connections

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_shield_list_connections(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/connections");
    client.get(&url).send().await?.json().await
}

