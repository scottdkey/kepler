// API module for path: /accounts/{account_id}/workers/observability/telemetry/values

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn telemetry.values.list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/observability/telemetry/values");
    client.post(&url).send().await?.json().await
}

