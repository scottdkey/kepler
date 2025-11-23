// API module for path: /zones/{zone_id}/origin_tls_client_auth/{certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_level_authenticated_origin_pulls_get_certificate_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/{certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zone_level_authenticated_origin_pulls_delete_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/origin_tls_client_auth/{certificate_id}");
    client.delete(&url).send().await?.json().await
}

