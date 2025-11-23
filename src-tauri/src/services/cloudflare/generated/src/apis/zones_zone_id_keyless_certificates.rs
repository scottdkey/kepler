// API module for path: /zones/{zone_id}/keyless_certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn keyless_ssl_for_a_zone_list_keyless_ssl_configurations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/keyless_certificates");
    client.get(&url).send().await?.json().await
}

pub async fn keyless_ssl_for_a_zone_create_keyless_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/keyless_certificates");
    client.post(&url).send().await?.json().await
}

