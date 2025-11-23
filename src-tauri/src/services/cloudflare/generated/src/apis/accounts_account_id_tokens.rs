// API module for path: /accounts/{account_id}/tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_api_tokens_list_tokens(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens");
    client.get(&url).send().await?.json().await
}

pub async fn account_api_tokens_create_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/tokens");
    client.post(&url).send().await?.json().await
}

