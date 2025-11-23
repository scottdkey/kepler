// API module for path: /user/audit_logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn audit_logs_get_user_audit_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/audit_logs");
    client.get(&url).send().await?.json().await
}

