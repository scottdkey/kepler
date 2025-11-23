// API module for path: /accounts/{account_id}/email-security/investigate/{postfix_id}/trace

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_get_message_trace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/investigate/{postfix_id}/trace");
    client.get(&url).send().await?.json().await
}

