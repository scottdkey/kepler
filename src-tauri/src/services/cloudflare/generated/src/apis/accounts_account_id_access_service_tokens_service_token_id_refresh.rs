// API module for path: /accounts/{account_id}/access/service_tokens/{service_token_id}/refresh

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_service_tokens_refresh_a_service_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/service_tokens/{service_token_id}/refresh");
    client.post(&url).send().await?.json().await
}

