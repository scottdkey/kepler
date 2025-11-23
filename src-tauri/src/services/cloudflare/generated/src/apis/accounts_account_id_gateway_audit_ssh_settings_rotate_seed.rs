// API module for path: /accounts/{account_id}/gateway/audit_ssh_settings/rotate_seed

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_rotate_ssh_account_seed(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/audit_ssh_settings/rotate_seed");
    client.post(&url).send().await?.json().await
}

