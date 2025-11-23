// API module for path: /accounts/{account_id}/email-security/investigate/release

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_post_release(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/investigate/release");
    client.post(&url).send().await?.json().await
}

