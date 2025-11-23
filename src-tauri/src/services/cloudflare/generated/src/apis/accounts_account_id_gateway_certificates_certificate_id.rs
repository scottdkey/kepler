// API module for path: /accounts/{account_id}/gateway/certificates/{certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_certificates_zero_trust_certificate_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/certificates/{certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_certificates_delete_zero_trust_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/certificates/{certificate_id}");
    client.delete(&url).send().await?.json().await
}

