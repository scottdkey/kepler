// API module for path: /accounts/{account_id}/email-security/settings/impersonation_registry

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_list_display_names(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/impersonation_registry");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_create_display_name(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/impersonation_registry");
    client.post(&url).send().await?.json().await
}

