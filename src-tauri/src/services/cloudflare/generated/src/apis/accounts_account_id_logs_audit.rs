// API module for path: /accounts/{account_id}/logs/audit

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn audit_logs_v2_get_account_audit_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/logs/audit");
    client.get(&url).send().await?.json().await
}

