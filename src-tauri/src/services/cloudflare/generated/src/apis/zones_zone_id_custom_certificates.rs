// API module for path: /zones/{zone_id}/custom_certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_ssl_for_a_zone_list_ssl_configurations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_certificates");
    client.get(&url).send().await?.json().await
}

pub async fn custom_ssl_for_a_zone_create_ssl_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/custom_certificates");
    client.post(&url).send().await?.json().await
}

