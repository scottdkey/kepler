// API module for path: /accounts/{account_id}/tokens/verify

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_api_tokens_verify_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens/verify");
    client.get(&url).send().await?.json().await
}

