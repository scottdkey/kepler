// API module for path: /zones/{zone_id}/access/certificates/{certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_mtls_authentication_get_an_mtls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates/{certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_mtls_authentication_update_an_mtls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates/{certificate_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zone_level_access_mtls_authentication_delete_an_mtls_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates/{certificate_id}");
    client.delete(&url).send().await?.json().await
}

