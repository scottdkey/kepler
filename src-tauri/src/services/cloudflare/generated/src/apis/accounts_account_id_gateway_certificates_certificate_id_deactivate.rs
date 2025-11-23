// API module for path: /accounts/{account_id}/gateway/certificates/{certificate_id}/deactivate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_certificates_deactivate_zero_trust_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/certificates/{certificate_id}/deactivate");
    client.post(&url).send().await?.json().await
}

