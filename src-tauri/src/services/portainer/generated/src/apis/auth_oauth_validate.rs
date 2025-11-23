// API module for path: /auth/oauth/validate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ValidateOAuth(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/auth/oauth/validate");
    client.post(&url).send().await?.json().await
}

