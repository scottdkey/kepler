// API module for path: /accounts/{account_id}/cni/cnis/{cni}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_cni(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/cnis/{cni}");
    client.get(&url).send().await?.json().await
}

pub async fn update_cni(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/cnis/{cni}");
    client.put(&url).send().await?.json().await
}

pub async fn delete_cni(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/cnis/{cni}");
    client.delete(&url).send().await?.json().await
}

