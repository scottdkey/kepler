// API module for path: /accounts/{account_id}/devices/posture/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_posture_rules_device_posture_rules_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn device_posture_rules_update_device_posture_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/{rule_id}");
    client.put(&url).send().await?.json().await
}

pub async fn device_posture_rules_delete_device_posture_rule(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/posture/{rule_id}");
    client.delete(&url).send().await?.json().await
}

