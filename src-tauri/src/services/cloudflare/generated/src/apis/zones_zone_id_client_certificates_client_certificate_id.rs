// API module for path: /zones/{zone_id}/client_certificates/{client_certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn client_certificate_for_a_zone_client_certificate_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/client_certificates/{client_certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn client_certificate_for_a_zone_delete_client_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/client_certificates/{client_certificate_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn client_certificate_for_a_zone_edit_client_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/client_certificates/{client_certificate_id}");
    client.patch(&url).send().await?.json().await
}

