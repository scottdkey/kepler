// API module for path: /accounts/{account_id}/gateway/certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_certificates_list_zero_trust_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/certificates");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_certificates_create_zero_trust_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/certificates");
    client.post(&url).send().await?.json().await
}

