// API module for path: /accounts/{account_id}/tokens/{token_id}/value

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_api_tokens_roll_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens/{token_id}/value");
    client.put(&url).send().await?.json().await
}

