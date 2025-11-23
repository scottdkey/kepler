// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/evaluations/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_fetch_evaluations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/evaluations/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn aig_config_delete_evaluations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/evaluations/{id}");
    client.delete(&url).send().await?.json().await
}

