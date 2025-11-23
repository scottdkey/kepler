// API module for path: /zones/{zone_id}/access/certificates/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_access_mtls_authentication_list_mtls_certificates_hostname_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates/settings");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_access_mtls_authentication_update_an_mtls_certificate_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/access/certificates/settings");
    client.put(&url).send().await?.json().await
}

