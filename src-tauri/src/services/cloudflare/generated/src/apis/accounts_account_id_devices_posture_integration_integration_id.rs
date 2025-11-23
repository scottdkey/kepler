// API module for path: /accounts/{account_id}/devices/posture/integration/{integration_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_posture_integrations_device_posture_integration_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/integration/{integration_id}");
    client.get(&url).send().await?.json().await
}

pub async fn device_posture_integrations_delete_device_posture_integration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/integration/{integration_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn device_posture_integrations_update_device_posture_integration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/integration/{integration_id}");
    client.patch(&url).send().await?.json().await
}

