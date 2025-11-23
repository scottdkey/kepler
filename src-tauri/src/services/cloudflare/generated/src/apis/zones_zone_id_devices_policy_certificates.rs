// API module for path: /zones/{zone_id}/devices/policy/certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_get_policy_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/devices/policy/certificates");
    client.get(&url).send().await?.json().await
}

pub async fn devices_update_policy_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/devices/policy/certificates");
    client.patch(&url).send().await?.json().await
}

