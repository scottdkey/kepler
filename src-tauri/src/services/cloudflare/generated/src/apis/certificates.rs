// API module for path: /certificates

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn origin_ca_list_certificates(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/certificates");
    client.get(&url).send().await?.json().await
}

pub async fn origin_ca_create_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/certificates");
    client.post(&url).send().await?.json().await
}

