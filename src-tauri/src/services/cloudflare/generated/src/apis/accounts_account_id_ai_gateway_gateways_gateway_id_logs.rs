// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_gateway_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/logs");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_delete_gateway_logs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/logs");
    client.delete(&url).send().await?.json().await
}

