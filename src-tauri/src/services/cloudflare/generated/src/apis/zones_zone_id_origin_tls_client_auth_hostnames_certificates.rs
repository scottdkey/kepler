// API module for path: /zones/{zone_id}/origin_tls_client_auth/hostnames/certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn per_hostname_authenticated_origin_pull_list_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/hostnames/certificates");
    client.get(&url).send().await?.json().await
}

pub async fn per_hostname_authenticated_origin_pull_upload_a_hostname_client_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/hostnames/certificates");
    client.post(&url).send().await?.json().await
}

