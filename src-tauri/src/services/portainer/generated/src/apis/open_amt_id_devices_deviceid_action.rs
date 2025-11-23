// API module for path: /open_amt/{id}/devices/{deviceId}/action

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeviceAction(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/open_amt/{id}/devices/{deviceId}/action");
    client.post(&url).send().await?.json().await
}

