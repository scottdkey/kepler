// API module for path: /zones/{zone_id}/access/certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_mtls_authentication_list_mtls_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_mtls_authentication_add_an_mtls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates");
    client.post(&url).send().await?.json().await
}

