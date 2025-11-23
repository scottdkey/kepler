// API module for path: /zones/{zone_id}/client_certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn client_certificate_for_a_zone_list_client_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/client_certificates");
    client.get(&url).send().await?.json().await
}

pub async fn client_certificate_for_a_zone_create_client_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/client_certificates");
    client.post(&url).send().await?.json().await
}

