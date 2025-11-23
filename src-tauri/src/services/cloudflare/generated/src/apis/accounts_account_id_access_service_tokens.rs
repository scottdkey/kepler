// API module for path: /accounts/{account_id}/access/service_tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn access_service_tokens_list_service_tokens(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/service_tokens");
    client.get(&url).send().await?.json().await
}

pub async fn access_service_tokens_create_a_service_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/access/service_tokens");
    client.post(&url).send().await?.json().await
}

