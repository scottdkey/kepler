// API module for path: /accounts/{account_id}/ai-gateway/gateways

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_gateway(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_create_gateway(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways");
    client.post(&url).send().await?.json().await
}

