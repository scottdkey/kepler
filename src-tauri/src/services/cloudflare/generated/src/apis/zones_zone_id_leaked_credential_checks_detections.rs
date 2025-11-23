// API module for path: /zones/{zone_id}/leaked-credential-checks/detections

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_product_api_leaked_credentials_list_detections(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks/detections");
    client.get(&url).send().await?.json().await
}

pub async fn waf_product_api_leaked_credentials_create_detection(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks/detections");
    client.post(&url).send().await?.json().await
}

