// API module for path: /accounts/{account_id}/email-security/settings/trusted_domains/{trusted_domain_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_get_trusted_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/trusted_domains/{trusted_domain_id}");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_delete_trusted_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/trusted_domains/{trusted_domain_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn email_security_update_trusted_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/trusted_domains/{trusted_domain_id}");
    client.patch(&url).send().await?.json().await
}

