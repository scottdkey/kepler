// API module for path: /accounts/{account_id}/email-security/settings/impersonation_registry/{display_name_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_get_display_name(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/impersonation_registry/{display_name_id}");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_delete_display_name(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/impersonation_registry/{display_name_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn email_security_update_display_name(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/impersonation_registry/{display_name_id}");
    client.patch(&url).send().await?.json().await
}

