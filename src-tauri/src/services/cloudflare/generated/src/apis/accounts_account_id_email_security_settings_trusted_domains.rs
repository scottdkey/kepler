// API module for path: /accounts/{account_id}/email-security/settings/trusted_domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_list_trusted_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/trusted_domains");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_create_trusted_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/trusted_domains");
    client.post(&url).send().await?.json().await
}

