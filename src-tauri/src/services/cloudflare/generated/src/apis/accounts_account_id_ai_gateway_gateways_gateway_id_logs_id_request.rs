// API module for path: /accounts/{account_id}/ai-gateway/gateways/{gateway_id}/logs/{id}/request

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn aig_config_get_gateway_log_request(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/ai-gateway/gateways/{gateway_id}/logs/{id}/request");
    client.get(&url).send().await?.json().await
}

