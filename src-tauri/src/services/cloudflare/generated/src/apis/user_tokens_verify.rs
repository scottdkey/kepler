// API module for path: /user/tokens/verify

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_api_tokens_verify_token(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/tokens/verify");
    client.get(&url).send().await?.json().await
}

