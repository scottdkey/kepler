// API module for path: /zones/{zone_id}/custom_certificates/{custom_certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_ssl_for_a_zone_ssl_configuration_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_certificates/{custom_certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn custom_ssl_for_a_zone_delete_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_certificates/{custom_certificate_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn custom_ssl_for_a_zone_edit_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_certificates/{custom_certificate_id}");
    client.patch(&url).send().await?.json().await
}

