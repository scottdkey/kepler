// API module for path: /zones/{zone_id}/speed_api/pages

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn speed_list_pages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/speed_api/pages");
    client.get(&url).send().await?.json().await
}

