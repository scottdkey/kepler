// API module for path: /accounts/{account_id}/intel/attack-surface-report/{issue_id}/dismiss

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn archive_security_center_insight_deprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/attack-surface-report/{issue_id}/dismiss");
    client.put(&url).send().await?.json().await
}

