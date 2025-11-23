// API module for path: /accounts/{account_id}/gateway/configuration/custom_certificate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_accounts_get_zero_trust_certificate_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/configuration/custom_certificate");
    client.get(&url).send().await?.json().await
}

