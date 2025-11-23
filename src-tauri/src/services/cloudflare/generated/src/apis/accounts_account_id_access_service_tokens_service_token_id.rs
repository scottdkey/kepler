// API module for path: /accounts/{account_id}/access/service_tokens/{service_token_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_service_tokens_get_a_service_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/service_tokens/{service_token_id}");
    client.get(&url).send().await?.json().await
}

pub async fn access_service_tokens_update_a_service_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/service_tokens/{service_token_id}");
    client.put(&url).send().await?.json().await
}

pub async fn access_service_tokens_delete_a_service_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/service_tokens/{service_token_id}");
    client.delete(&url).send().await?.json().await
}

