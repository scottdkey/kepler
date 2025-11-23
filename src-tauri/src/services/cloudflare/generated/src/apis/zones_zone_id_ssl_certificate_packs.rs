// API module for path: /zones/{zone_id}/ssl/certificate_packs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn certificate_packs_list_certificate_packs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/certificate_packs");
    client.get(&url).send().await?.json().await
}

