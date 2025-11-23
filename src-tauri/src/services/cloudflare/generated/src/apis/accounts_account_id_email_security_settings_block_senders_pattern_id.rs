// API module for path: /accounts/{account_id}/email-security/settings/block_senders/{pattern_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_get_blocked_sender(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/block_senders/{pattern_id}");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_delete_blocked_sender(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/block_senders/{pattern_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn email_security_update_blocked_sender(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/block_senders/{pattern_id}");
    client.patch(&url).send().await?.json().await
}

