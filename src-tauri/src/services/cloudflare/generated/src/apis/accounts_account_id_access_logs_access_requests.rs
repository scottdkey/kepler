// API module for path: /accounts/{account_id}/access/logs/access_requests

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_authentication_logs_get_access_authentication_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/logs/access_requests");
    client.get(&url).send().await?.json().await
}

