// API module for path: /certificates/{certificate_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn origin_ca_get_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/certificates/{certificate_id}");
    client.get(&url).send().await?.json().await
}

pub async fn origin_ca_revoke_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/certificates/{certificate_id}");
    client.delete(&url).send().await?.json().await
}

