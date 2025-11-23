// API module for path: /zones/{zone_id}/ssl/certificate_packs/order

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn certificate_packs_order_advanced_certificate_manager_certificate_pack(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/certificate_packs/order");
    client.post(&url).send().await?.json().await
}

