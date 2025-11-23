// API module for path: /organizations/{organization_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Organizations_retrieve(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}");
    client.get(&url).send().await?.json().await
}

pub async fn Organizations_modify(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}");
    client.put(&url).send().await?.json().await
}

pub async fn Organizations_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/organizations/{organization_id}");
    client.delete(&url).send().await?.json().await
}

