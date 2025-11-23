// API module for path: /accounts/{account_id}/tokens/{token_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_api_tokens_token_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens/{token_id}");
    client.get(&url).send().await?.json().await
}

pub async fn account_api_tokens_update_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens/{token_id}");
    client.put(&url).send().await?.json().await
}

pub async fn account_api_tokens_delete_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens/{token_id}");
    client.delete(&url).send().await?.json().await
}

