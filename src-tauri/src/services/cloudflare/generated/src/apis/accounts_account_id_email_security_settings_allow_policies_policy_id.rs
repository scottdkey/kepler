// API module for path: /accounts/{account_id}/email-security/settings/allow_policies/{policy_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn email_security_get_allow_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/allow_policies/{policy_id}");
    client.get(&url).send().await?.json().await
}

pub async fn email_security_delete_allow_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/allow_policies/{policy_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn email_security_update_allow_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/email-security/settings/allow_policies/{policy_id}");
    client.patch(&url).send().await?.json().await
}

