// API module for path: /zones/{zone_id}/origin_tls_client_auth

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_authenticated_origin_pulls_list_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_authenticated_origin_pulls_upload_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth");
    client.post(&url).send().await?.json().await
}

