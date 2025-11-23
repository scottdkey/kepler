// API module for path: /accounts/{account_id}/mtls_certificates/{mtls_certificate_id}/associations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn m_tls_certificate_management_list_m_tls_certificate_associations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/mtls_certificates/{mtls_certificate_id}/associations");
    client.get(&url).send().await?.json().await
}

