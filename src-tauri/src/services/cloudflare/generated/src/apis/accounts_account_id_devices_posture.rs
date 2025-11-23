// API module for path: /accounts/{account_id}/devices/posture

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_posture_rules_list_device_posture_rules(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture");
    client.get(&url).send().await?.json().await
}

pub async fn device_posture_rules_create_device_posture_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture");
    client.post(&url).send().await?.json().await
}

