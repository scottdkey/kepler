// API module for path: /accounts/{account_id}/email-security/settings/allow_policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_list_allow_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/allow_policies");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_create_allow_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/allow_policies");
    client.post(&url).send().await?.json().await
}

