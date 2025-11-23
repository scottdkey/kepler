// API module for path: /accounts/{account_id}/mtls_certificates/{mtls_certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn m_tls_certificate_management_get_m_tls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mtls_certificates/{mtls_certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn m_tls_certificate_management_delete_m_tls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mtls_certificates/{mtls_certificate_id}");
    client.delete(&url).send().await?.json().await
}

