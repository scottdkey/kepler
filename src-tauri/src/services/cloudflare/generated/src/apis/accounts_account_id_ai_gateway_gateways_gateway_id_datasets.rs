// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_dataset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_create_dataset(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/datasets");
    client.post(&url).send().await?.json().await
}

