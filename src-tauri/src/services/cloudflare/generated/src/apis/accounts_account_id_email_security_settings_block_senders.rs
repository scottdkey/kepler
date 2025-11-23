// API module for path: /accounts/{account_id}/email-security/settings/block_senders

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_list_blocked_senders(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/block_senders");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_create_blocked_sender(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/block_senders");
    client.post(&url).send().await?.json().await
}

