// API module for path: /accounts/{account_id}/gateway/audit_ssh_settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_get_audit_ssh_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/audit_ssh_settings");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_update_audit_ssh_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/audit_ssh_settings");
    client.put(&url).send().await?.json().await
}

