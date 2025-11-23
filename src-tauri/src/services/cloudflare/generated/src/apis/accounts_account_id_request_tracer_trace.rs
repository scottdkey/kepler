// API module for path: /accounts/{account_id}/request-tracer/trace

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_request_tracer_request_trace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/request-tracer/trace");
    client.post(&url).send().await?.json().await
}

