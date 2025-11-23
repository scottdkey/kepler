// API module for path: /accounts/{account_id}/email-security/settings/trusted_domains/batch

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_batch_trusted_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/trusted_domains/batch");
    client.post(&url).send().await?.json().await
}

