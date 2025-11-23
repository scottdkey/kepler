// API module for path: /accounts/{account_id}/diagnostics/traceroute

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn diagnostics_traceroute(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/diagnostics/traceroute");
    client.post(&url).send().await?.json().await
}

