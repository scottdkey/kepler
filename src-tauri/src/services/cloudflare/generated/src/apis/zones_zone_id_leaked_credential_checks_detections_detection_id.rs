// API module for path: /zones/{zone_id}/leaked-credential-checks/detections/{detection_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn waf_product_api_leaked_credentials_get_detection(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks/detections/{detection_id}");
    client.get(&url).send().await?.json().await
}

pub async fn waf_product_api_leaked_credentials_update_detection(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks/detections/{detection_id}");
    client.put(&url).send().await?.json().await
}

pub async fn waf_product_api_leaked_credentials_delete_detection(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/leaked-credential-checks/detections/{detection_id}");
    client.delete(&url).send().await?.json().await
}

