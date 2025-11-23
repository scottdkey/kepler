// API module for path: /zones/{zone_id}/page_shield/scripts/{script_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_shield_get_script(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield/scripts/{script_id}");
    client.get(&url).send().await?.json().await
}

