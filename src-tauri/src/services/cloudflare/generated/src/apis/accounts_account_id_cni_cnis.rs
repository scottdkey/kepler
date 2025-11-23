// API module for path: /accounts/{account_id}/cni/cnis

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_cnis(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/cnis");
    client.get(&url).send().await?.json().await
}

pub async fn create_cni(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/cnis");
    client.post(&url).send().await?.json().await
}

