// API module for path: /user/tokens

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_api_tokens_list_tokens(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/tokens");
    client.get(&url).send().await?.json().await
}

pub async fn user_api_tokens_create_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/tokens");
    client.post(&url).send().await?.json().await
}

