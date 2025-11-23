// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_fetch_dataset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_update_dataset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn aig_config_delete_dataset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets/{id}");
    client.delete(&url).send().await?.json().await
}

