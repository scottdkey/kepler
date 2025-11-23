// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/evaluations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_list_evaluations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/evaluations");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_create_evaluations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/evaluations");
    client.post(&url).send().await?.json().await
}

