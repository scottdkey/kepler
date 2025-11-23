// API module for path: /accounts/{account_id}/mtls_certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn m_tls_certificate_management_list_m_tls_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mtls_certificates");
    client.get(&url).send().await?.json().await
}

pub async fn m_tls_certificate_management_upload_m_tls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mtls_certificates");
    client.post(&url).send().await?.json().await
}

