// API module for path: /accounts/{account_id}/devices/posture/integration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_posture_integrations_list_device_posture_integrations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/integration");
    client.get(&url).send().await?.json().await
}

pub async fn device_posture_integrations_create_device_posture_integration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/integration");
    client.post(&url).send().await?.json().await
}

