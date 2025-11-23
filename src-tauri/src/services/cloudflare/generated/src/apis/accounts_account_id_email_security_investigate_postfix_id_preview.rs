// API module for path: /accounts/{account_id}/email-security/investigate/{postfix_id}/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_get_message_preview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/investigate/{postfix_id}/preview");
    client.get(&url).send().await?.json().await
}

