// API module for path: /accounts/{account_id}/email-security/settings/domains

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_list_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/domains");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_delete_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/domains");
    client.delete(&url).send().await?.json().await
}

