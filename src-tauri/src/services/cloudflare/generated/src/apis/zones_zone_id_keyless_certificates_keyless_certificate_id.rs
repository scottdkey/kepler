// API module for path: /zones/{zone_id}/keyless_certificates/{keyless_certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn keyless_ssl_for_a_zone_get_keyless_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/keyless_certificates/{keyless_certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn keyless_ssl_for_a_zone_delete_keyless_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/keyless_certificates/{keyless_certificate_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn keyless_ssl_for_a_zone_edit_keyless_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/keyless_certificates/{keyless_certificate_id}");
    client.patch(&url).send().await?.json().await
}

